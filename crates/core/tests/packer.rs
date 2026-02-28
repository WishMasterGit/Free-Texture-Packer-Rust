mod common;

use free_texture_packer_core::packer;
use free_texture_packer_core::packer::types::{MaxRectsMethod, Rect};

// ─── Helpers ──────────────────────────────────────────────────────────────────

/// Verify no two sprites in any atlas page have overlapping frames.
fn atlases_have_no_overlaps(atlases: &[free_texture_packer_core::packer::types::Atlas]) -> bool {
    for atlas in atlases {
        let sprites = &atlas.sprites;
        for i in 0..sprites.len() {
            for j in (i + 1)..sprites.len() {
                if common::rects_overlap(&sprites[i].frame, &sprites[j].frame) {
                    return false;
                }
            }
        }
    }
    true
}

/// All frame rects must lie within the atlas bounds.
fn all_frames_in_bounds(atlases: &[free_texture_packer_core::packer::types::Atlas]) -> bool {
    for atlas in atlases {
        for sprite in &atlas.sprites {
            if !common::rect_within(&sprite.frame, atlas.width, atlas.height) {
                return false;
            }
        }
    }
    true
}

fn is_power_of_two(v: u32) -> bool {
    v > 0 && (v & (v - 1)) == 0
}

// ─── Basic correctness ────────────────────────────────────────────────────────

#[test]
fn pack_empty_sprite_list_returns_no_atlases() {
    let atlases = packer::pack(&[], &common::bare_settings());
    assert!(atlases.is_empty());
}

#[test]
fn pack_single_sprite_produces_exactly_one_atlas() {
    let sprites = vec![common::make_sprite(
        "a",
        common::solid_rgba(16, 16, [255, 0, 0, 255]),
    )];
    let atlases = packer::pack(&sprites, &common::bare_settings());
    assert_eq!(atlases.len(), 1);
}

#[test]
fn pack_single_sprite_frame_at_origin() {
    let sprites = vec![common::make_sprite(
        "a",
        common::solid_rgba(16, 16, [255, 0, 0, 255]),
    )];
    let atlases = packer::pack(&sprites, &common::bare_settings());
    assert_eq!(atlases[0].sprites.len(), 1);
    let frame = &atlases[0].sprites[0].frame;
    assert_eq!(frame.x, 0);
    assert_eq!(frame.y, 0);
}

#[test]
fn pack_single_sprite_frame_dimensions_match_image() {
    let sprites = vec![common::make_sprite(
        "a",
        common::solid_rgba(30, 20, [0, 255, 0, 255]),
    )];
    let atlases = packer::pack(&sprites, &common::bare_settings());
    let frame = &atlases[0].sprites[0].frame;
    assert_eq!(frame.w, 30);
    assert_eq!(frame.h, 20);
}

#[test]
fn pack_multiple_sprites_all_placed() {
    let mut settings = common::bare_settings();
    settings.max_width = 512;
    settings.max_height = 512;

    let sprites: Vec<_> = (0..10)
        .map(|i| {
            common::make_sprite(
                &format!("s{}", i),
                common::solid_rgba(20, 20, [i * 25, 0, 0, 255]),
            )
        })
        .collect();

    let atlases = packer::pack(&sprites, &settings);
    let total_placed: usize = atlases.iter().map(|a| a.sprites.len()).sum();
    assert_eq!(total_placed, sprites.len());
}

#[test]
fn pack_no_overlaps_between_frames() {
    let mut settings = common::bare_settings();
    settings.max_width = 256;
    settings.max_height = 256;

    let sprites: Vec<_> = (0..15)
        .map(|i| {
            common::make_sprite(
                &format!("s{}", i),
                common::solid_rgba(30, 20, [0, 0, i * 17, 255]),
            )
        })
        .collect();

    let atlases = packer::pack(&sprites, &settings);
    assert!(
        atlases_have_no_overlaps(&atlases),
        "frame rects must not overlap"
    );
}

#[test]
fn pack_all_frames_within_atlas_bounds() {
    let mut settings = common::bare_settings();
    settings.max_width = 256;
    settings.max_height = 256;

    let sprites: Vec<_> = (0..12)
        .map(|i| {
            common::make_sprite(
                &format!("s{}", i),
                common::solid_rgba(25, 25, [255, i * 20, 0, 255]),
            )
        })
        .collect();

    let atlases = packer::pack(&sprites, &settings);
    assert!(all_frames_in_bounds(&atlases));
}

#[test]
fn pack_atlas_image_has_correct_dimensions() {
    let sprites = vec![common::make_sprite(
        "a",
        common::solid_rgba(16, 16, [255, 0, 0, 255]),
    )];
    let atlases = packer::pack(&sprites, &common::bare_settings());
    let a = &atlases[0];
    assert_eq!(a.image.width(), a.width);
    assert_eq!(a.image.height(), a.height);
}

#[test]
fn pack_sprite_names_preserved() {
    let sprites = vec![
        common::make_sprite("hero", common::solid_rgba(10, 10, [255, 0, 0, 255])),
        common::make_sprite("enemy", common::solid_rgba(10, 10, [0, 255, 0, 255])),
    ];
    let atlases = packer::pack(&sprites, &common::bare_settings());
    let names: std::collections::HashSet<&str> =
        atlases[0].sprites.iter().map(|s| s.name.as_str()).collect();
    assert!(names.contains("hero"));
    assert!(names.contains("enemy"));
}

// ─── Padding ──────────────────────────────────────────────────────────────────

#[test]
fn pack_zero_padding_frame_at_exact_position() {
    let mut settings = common::bare_settings();
    settings.padding = 0;

    let sprites = vec![common::make_sprite(
        "a",
        common::solid_rgba(10, 10, [255, 0, 0, 255]),
    )];
    let atlases = packer::pack(&sprites, &settings);
    let frame = &atlases[0].sprites[0].frame;
    assert_eq!(frame.x, 0);
    assert_eq!(frame.y, 0);
}

#[test]
fn pack_nonzero_padding_shifts_frame_inward() {
    let mut settings = common::bare_settings();
    settings.padding = 4;
    settings.fixed_size = true;
    settings.max_width = 64;
    settings.max_height = 64;

    let sprites = vec![common::make_sprite(
        "a",
        common::solid_rgba(10, 10, [255, 0, 0, 255]),
    )];
    let atlases = packer::pack(&sprites, &settings);
    let frame = &atlases[0].sprites[0].frame;
    // Frame should be inset by padding on each side from the padded placement.
    assert_eq!(frame.x, 4);
    assert_eq!(frame.y, 4);
}

// ─── Power-of-two ─────────────────────────────────────────────────────────────

#[test]
fn pack_power_of_two_atlas_dimensions_are_pot() {
    let mut settings = common::bare_settings();
    settings.power_of_two = true;
    settings.padding = 0;

    let sprites: Vec<_> = (0..5)
        .map(|i| {
            common::make_sprite(
                &format!("s{}", i),
                common::solid_rgba(17, 13, [0, 0, 0, 255]),
            )
        })
        .collect();

    let atlases = packer::pack(&sprites, &settings);
    for atlas in &atlases {
        assert!(
            is_power_of_two(atlas.width),
            "width {} not PoT",
            atlas.width
        );
        assert!(
            is_power_of_two(atlas.height),
            "height {} not PoT",
            atlas.height
        );
    }
}

#[test]
fn pack_power_of_two_disabled_may_use_odd_dimensions() {
    let mut settings = common::bare_settings();
    settings.power_of_two = false;
    settings.fixed_size = false;
    settings.padding = 0;

    // Single 3×5 sprite → atlas need not be PoT
    let sprites = vec![common::make_sprite(
        "a",
        common::solid_rgba(3, 5, [0, 0, 0, 255]),
    )];
    let atlases = packer::pack(&sprites, &settings);
    // We don't assert non-PoT (the heuristic might round up), but the atlas must
    // contain the frame.
    assert_eq!(atlases.len(), 1);
    assert_eq!(atlases[0].sprites.len(), 1);
}

// ─── Fixed size ───────────────────────────────────────────────────────────────

#[test]
fn pack_fixed_size_uses_exact_max_dimensions() {
    let mut settings = common::bare_settings();
    settings.fixed_size = true;
    settings.max_width = 128;
    settings.max_height = 64;

    let sprites = vec![common::make_sprite(
        "a",
        common::solid_rgba(10, 10, [0, 0, 0, 255]),
    )];
    let atlases = packer::pack(&sprites, &settings);
    assert_eq!(atlases[0].width, 128);
    assert_eq!(atlases[0].height, 64);
}

// ─── Multi-page ───────────────────────────────────────────────────────────────

#[test]
fn pack_overflow_creates_multiple_pages() {
    let mut settings = common::bare_settings();
    settings.fixed_size = true;
    settings.max_width = 32;
    settings.max_height = 32;
    settings.padding = 0;

    // 4 × 20×20 sprites — each page can hold only 1 (32×32 bin).
    let sprites: Vec<_> = (0..4)
        .map(|i| {
            common::make_sprite(
                &format!("s{}", i),
                common::solid_rgba(20, 20, [0, 0, 0, 255]),
            )
        })
        .collect();

    let atlases = packer::pack(&sprites, &settings);
    assert!(
        atlases.len() >= 2,
        "expected multiple pages, got {}",
        atlases.len()
    );
}

#[test]
fn pack_multi_page_sequential_page_numbers() {
    let mut settings = common::bare_settings();
    settings.fixed_size = true;
    settings.max_width = 16;
    settings.max_height = 16;
    settings.padding = 0;

    let sprites: Vec<_> = (0..4)
        .map(|i| {
            common::make_sprite(
                &format!("s{}", i),
                common::solid_rgba(14, 14, [0, 0, 0, 255]),
            )
        })
        .collect();

    let atlases = packer::pack(&sprites, &settings);
    for (expected_page, atlas) in atlases.iter().enumerate() {
        assert_eq!(atlas.page, expected_page);
    }
}

#[test]
fn pack_multi_page_total_sprites_equals_input() {
    let mut settings = common::bare_settings();
    settings.fixed_size = true;
    settings.max_width = 32;
    settings.max_height = 32;
    settings.padding = 0;

    let sprites: Vec<_> = (0..6)
        .map(|i| {
            common::make_sprite(
                &format!("s{}", i),
                common::solid_rgba(20, 20, [0, 0, 0, 255]),
            )
        })
        .collect();

    let atlases = packer::pack(&sprites, &settings);
    let total: usize = atlases.iter().map(|a| a.sprites.len()).sum();
    assert_eq!(total, sprites.len());
}

// ─── Deduplication ───────────────────────────────────────────────────────────

#[test]
fn pack_detect_identical_shares_frame_between_duplicates() {
    let mut settings = common::bare_settings();
    settings.detect_identical = true;
    settings.fixed_size = true;
    settings.max_width = 128;
    settings.max_height = 128;
    settings.padding = 0;

    let img = common::solid_rgba(10, 10, [42, 42, 42, 255]);
    let sprites = vec![
        common::make_sprite("copy_a", img.clone()),
        common::make_sprite("copy_b", img),
    ];

    let atlases = packer::pack(&sprites, &settings);
    assert_eq!(atlases.len(), 1);
    let s = &atlases[0].sprites;
    assert_eq!(s.len(), 2);

    // The duplicate should share the same frame rect as the canonical.
    let frame_a = &s.iter().find(|p| p.name == "copy_a").unwrap().frame;
    let frame_b = &s.iter().find(|p| p.name == "copy_b").unwrap().frame;
    assert_eq!(frame_a, frame_b, "duplicate frames should be identical");
}

#[test]
fn pack_detect_identical_records_duplicate_of() {
    let mut settings = common::bare_settings();
    settings.detect_identical = true;
    settings.fixed_size = true;
    settings.max_width = 128;
    settings.max_height = 128;
    settings.padding = 0;

    let img = common::solid_rgba(8, 8, [1, 2, 3, 255]);
    let sprites = vec![
        common::make_sprite("orig", img.clone()),
        common::make_sprite("dup", img),
    ];

    let atlases = packer::pack(&sprites, &settings);
    let dup = atlases[0].sprites.iter().find(|s| s.name == "dup").unwrap();
    assert!(
        dup.duplicate_of.is_some(),
        "duplicate sprite should have duplicate_of set"
    );
}

#[test]
fn pack_detect_identical_disabled_places_both_independently() {
    let mut settings = common::bare_settings();
    settings.detect_identical = false;
    settings.fixed_size = true;
    settings.max_width = 128;
    settings.max_height = 128;
    settings.padding = 0;

    let img = common::solid_rgba(8, 8, [9, 9, 9, 255]);
    let sprites = vec![
        common::make_sprite("a", img.clone()),
        common::make_sprite("b", img),
    ];

    let atlases = packer::pack(&sprites, &settings);
    let s = &atlases[0].sprites;
    assert_eq!(s.len(), 2);

    // Without dedup each sprite should have duplicate_of = None.
    for sp in s {
        assert!(sp.duplicate_of.is_none());
    }
    // They must not share the same frame (would waste space but correctness check).
    assert_ne!(
        s[0].frame, s[1].frame,
        "non-dedup sprites should have distinct frames"
    );
}

// ─── Trim metadata propagation ────────────────────────────────────────────────

#[test]
fn pack_untrimmed_sprite_has_trimmed_false() {
    let settings = common::bare_settings();
    let sprites = vec![common::make_sprite(
        "a",
        common::solid_rgba(10, 10, [255, 0, 0, 255]),
    )];
    let atlases = packer::pack(&sprites, &settings);
    assert!(!atlases[0].sprites[0].trimmed);
}

#[test]
fn pack_trimmed_sprite_has_trimmed_true_and_correct_source_size() {
    let settings = common::bare_settings();

    // Original is 20×20, trimmed image is 8×8 at offset (6, 6).
    let original = common::solid_rgba(20, 20, [0, 0, 0, 0]);
    let trimmed = common::solid_rgba(8, 8, [255, 0, 0, 255]);
    let trim_rect = Rect {
        x: 6,
        y: 6,
        w: 8,
        h: 8,
    };
    let sprite = common::make_sprite_trimmed("trimmed_sprite", original, trimmed, trim_rect);

    let atlases = packer::pack(&[sprite], &settings);
    let ps = &atlases[0].sprites[0];
    assert!(ps.trimmed);
    assert_eq!(ps.source_size.w, 20);
    assert_eq!(ps.source_size.h, 20);
    assert_eq!(ps.sprite_source_size.x, 6);
    assert_eq!(ps.sprite_source_size.y, 6);
    assert_eq!(ps.sprite_source_size.w, 8);
    assert_eq!(ps.sprite_source_size.h, 8);
}

// ─── All heuristics produce valid output ──────────────────────────────────────

#[test]
fn pack_all_heuristics_produce_valid_atlases() {
    let methods = [
        MaxRectsMethod::BestShortSideFit,
        MaxRectsMethod::BestLongSideFit,
        MaxRectsMethod::BestAreaFit,
        MaxRectsMethod::BottomLeftRule,
        MaxRectsMethod::ContactPointRule,
    ];

    let sprites: Vec<_> = (0..8)
        .map(|i| {
            common::make_sprite(
                &format!("s{}", i),
                common::solid_rgba(15, 10, [0, 0, 0, 255]),
            )
        })
        .collect();

    for method in &methods {
        let mut settings = common::bare_settings();
        settings.method = method.clone();
        settings.max_width = 256;
        settings.max_height = 256;

        let atlases = packer::pack(&sprites, &settings);
        let total: usize = atlases.iter().map(|a| a.sprites.len()).sum();
        assert_eq!(
            total,
            sprites.len(),
            "method {:?} must place all sprites",
            method
        );
        assert!(
            atlases_have_no_overlaps(&atlases),
            "method {:?} produced overlapping frames",
            method
        );
        assert!(
            all_frames_in_bounds(&atlases),
            "method {:?} produced out-of-bounds frames",
            method
        );
    }
}
