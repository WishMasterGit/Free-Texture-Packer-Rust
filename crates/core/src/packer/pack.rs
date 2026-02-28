use crate::image_proc;
use crate::packer::maxrects::MaxRects;
use crate::packer::types::{Atlas, PackedSprite, PackerSettings, Rect, SpriteEntry};
use std::collections::HashMap;

/// Minimum atlas side length used when estimating bin size from sprite areas.
const MIN_BIN_SIZE: u32 = 64;

pub fn pack(sprites: &[SpriteEntry], settings: &PackerSettings) -> Vec<Atlas> {
    if sprites.is_empty() {
        return Vec::new();
    }

    // Build list of (index, effective_w, effective_h)
    let mut items: Vec<(usize, u32, u32)> = sprites
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let img = s.effective_image();
            (i, img.width(), img.height())
        })
        .collect();

    // Deduplication: hash pixel bytes
    // dedup_map: duplicate index -> canonical index
    let mut dedup_map: HashMap<usize, usize> = HashMap::new();
    if settings.detect_identical {
        let mut hash_to_first: HashMap<u64, usize> = HashMap::new();
        for &(i, _, _) in &items {
            let img = sprites[i].effective_image();
            let hash = pixel_hash(img.to_rgba8().as_raw());
            if let Some(&first) = hash_to_first.get(&hash) {
                dedup_map.insert(i, first);
            } else {
                hash_to_first.insert(hash, i);
            }
        }
    }

    // Sort: non-duplicates first, then by max side descending
    items.sort_by(|&(ai, aw, ah), &(bi, bw, bh)| {
        let a_dup = dedup_map.contains_key(&ai);
        let b_dup = dedup_map.contains_key(&bi);
        if a_dup != b_dup {
            return a_dup.cmp(&b_dup);
        }
        let a_max = aw.max(ah);
        let b_max = bw.max(bh);
        b_max.cmp(&a_max)
    });

    let pad = settings.padding;
    let ext = settings.extrude;

    let mut atlases: Vec<Atlas> = Vec::new();
    let mut remaining: Vec<(usize, u32, u32)> = items;
    let mut page = 0;

    while !remaining.is_empty() {
        let (bin_w, bin_h) = determine_bin_size(&remaining, settings, pad, ext);
        let mut packer = MaxRects::new(bin_w, bin_h, settings.allow_rotation);

        // placed_this_page: (sprite_index, frame_rect, rotated)
        let mut placed_this_page: Vec<(usize, Rect, bool)> = Vec::new();
        // next_remaining: items that didn't fit or can't resolve this page
        let mut next_remaining: Vec<(usize, u32, u32)> = Vec::new();

        // Separate into canonical (non-duplicate) and duplicate items
        let mut canonicals: Vec<(usize, u32, u32)> = Vec::new();
        let mut duplicates: Vec<(usize, u32, u32)> = Vec::new();
        for item in remaining {
            if dedup_map.contains_key(&item.0) {
                duplicates.push(item);
            } else {
                canonicals.push(item);
            }
        }

        // Place all canonical sprites first
        for (idx, ew, eh) in canonicals {
            let padded_w = ew + pad * 2 + ext * 2;
            let padded_h = eh + pad * 2 + ext * 2;

            if let Some(rect) = packer.insert(padded_w, padded_h, &settings.method) {
                let rotated = rect.w == padded_h && rect.h == padded_w && ew != eh;
                let actual_rect = Rect {
                    x: rect.x + pad as i32 + ext as i32,
                    y: rect.y + pad as i32 + ext as i32,
                    w: if rotated { eh } else { ew },
                    h: if rotated { ew } else { eh },
                };
                placed_this_page.push((idx, actual_rect, rotated));
            } else {
                next_remaining.push((idx, ew, eh));
            }
        }

        // Assign duplicate sprites — they reuse the canonical's frame
        for (idx, ew, eh) in duplicates {
            let canonical = dedup_map[&idx];
            if let Some(&(_, ref frame, rotated)) =
                placed_this_page.iter().find(|(ci, _, _)| *ci == canonical)
            {
                placed_this_page.push((idx, frame.clone(), rotated));
            } else {
                // Canonical wasn't placed this page — defer to next page
                next_remaining.push((idx, ew, eh));
            }
        }

        // Build packed sprites for this page
        let mut packed_sprites: Vec<PackedSprite> = Vec::new();
        for (idx, frame, rotated) in &placed_this_page {
            let sprite = &sprites[*idx];
            let orig_size = sprite.original_size();
            let trimmed = sprite.trimmed_image.is_some();
            let sprite_source_size = if trimmed {
                sprite.trim_rect.clone()
            } else {
                Rect {
                    x: 0,
                    y: 0,
                    w: orig_size.w,
                    h: orig_size.h,
                }
            };
            let dup_of = dedup_map.get(idx).copied();

            packed_sprites.push(PackedSprite {
                name: sprite.name.clone(),
                frame: frame.clone(),
                source_size: orig_size,
                sprite_source_size,
                rotated: *rotated,
                trimmed,
                duplicate_of: dup_of,
            });
        }

        // Composite: only draw non-duplicate sprites onto the canvas
        let placed_for_composite: Vec<(&SpriteEntry, &Rect, bool)> = placed_this_page
            .iter()
            .filter(|(idx, _, _)| !dedup_map.contains_key(idx))
            .map(|(idx, rect, rot)| (&sprites[*idx], rect, *rot))
            .collect();

        let atlas_image =
            image_proc::composite_atlas(&placed_for_composite, settings, bin_w, bin_h);

        let any_placed = !placed_this_page.is_empty();

        atlases.push(Atlas {
            image: atlas_image,
            sprites: packed_sprites,
            page,
            width: bin_w,
            height: bin_h,
        });

        remaining = next_remaining;
        page += 1;

        // Safety: if nothing was placed (all too big to fit), stop
        if !any_placed {
            break;
        }
    }

    atlases
}

fn determine_bin_size(
    items: &[(usize, u32, u32)],
    settings: &PackerSettings,
    pad: u32,
    ext: u32,
) -> (u32, u32) {
    if settings.fixed_size {
        return (settings.max_width, settings.max_height);
    }

    // Sum of padded areas as heuristic starting point
    let total_area: u64 = items
        .iter()
        .map(|&(_, w, h)| ((w + pad * 2 + ext * 2) as u64) * ((h + pad * 2 + ext * 2) as u64))
        .sum();

    let side = (total_area as f64).sqrt() as u32 + pad * 2;
    let side = side.max(MIN_BIN_SIZE);

    let (mut bin_w, mut bin_h) = if settings.power_of_two {
        let w = next_power_of_two(side);
        let h = next_power_of_two(side);
        (w, h)
    } else {
        (side, side)
    };

    bin_w = bin_w.min(settings.max_width);
    bin_h = bin_h.min(settings.max_height);

    (bin_w, bin_h)
}

fn next_power_of_two(v: u32) -> u32 {
    if v == 0 {
        return 1;
    }
    let mut n = 1u32;
    while n < v {
        n <<= 1;
    }
    n
}

fn pixel_hash(bytes: &[u8]) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}
