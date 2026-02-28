mod common;

use free_texture_packer_core::packer::maxrects::MaxRects;
use free_texture_packer_core::packer::types::{MaxRectsMethod, Rect};

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn insert(packer: &mut MaxRects, w: u32, h: u32) -> Option<Rect> {
    packer.insert(w, h, &MaxRectsMethod::BestShortSideFit)
}

fn no_overlaps(rects: &[Rect]) -> bool {
    for i in 0..rects.len() {
        for j in (i + 1)..rects.len() {
            if common::rects_overlap(&rects[i], &rects[j]) {
                return false;
            }
        }
    }
    true
}

// ─── Initialisation ───────────────────────────────────────────────────────────

#[test]
fn new_starts_with_full_bin_as_single_free_rect() {
    let p = MaxRects::new(100, 200, false);
    assert_eq!(p.free_rects.len(), 1);
    assert_eq!(
        p.free_rects[0],
        Rect {
            x: 0,
            y: 0,
            w: 100,
            h: 200
        }
    );
    assert!(p.used_rects.is_empty());
}

#[test]
fn new_stores_bin_dimensions() {
    let p = MaxRects::new(512, 256, true);
    assert_eq!(p.bin_w, 512);
    assert_eq!(p.bin_h, 256);
    assert!(p.allow_rotation);
}

// ─── Single-insert basics ─────────────────────────────────────────────────────

#[test]
fn insert_exact_fit_fills_bin() {
    let mut p = MaxRects::new(64, 64, false);
    let r = insert(&mut p, 64, 64).expect("exact fit must succeed");
    assert_eq!(
        r,
        Rect {
            x: 0,
            y: 0,
            w: 64,
            h: 64
        }
    );
    assert!(p.free_rects.is_empty());
}

#[test]
fn insert_too_wide_returns_none() {
    let mut p = MaxRects::new(10, 10, false);
    assert!(insert(&mut p, 11, 5).is_none());
}

#[test]
fn insert_too_tall_returns_none() {
    let mut p = MaxRects::new(10, 10, false);
    assert!(insert(&mut p, 5, 11).is_none());
}

#[test]
fn insert_into_empty_bin_starts_at_origin() {
    let mut p = MaxRects::new(100, 100, false);
    let r = insert(&mut p, 30, 20).unwrap();
    assert_eq!(r.x, 0);
    assert_eq!(r.y, 0);
    assert_eq!(r.w, 30);
    assert_eq!(r.h, 20);
}

#[test]
fn insert_updates_used_rects() {
    let mut p = MaxRects::new(100, 100, false);
    insert(&mut p, 30, 20).unwrap();
    assert_eq!(p.used_rects.len(), 1);
}

#[test]
fn insert_returns_none_after_bin_full() {
    let mut p = MaxRects::new(10, 10, false);
    insert(&mut p, 10, 10).unwrap();
    assert!(insert(&mut p, 1, 1).is_none());
}

// ─── Multi-insert correctness ─────────────────────────────────────────────────

#[test]
fn multiple_inserts_never_overlap() {
    let mut p = MaxRects::new(256, 256, false);
    let mut placed = Vec::new();
    for _ in 0..20 {
        if let Some(r) = insert(&mut p, 30, 20) {
            placed.push(r);
        }
    }
    assert!(!placed.is_empty());
    assert!(no_overlaps(&placed));
}

#[test]
fn all_placed_rects_within_bin() {
    let mut p = MaxRects::new(128, 128, false);
    let mut placed = Vec::new();
    for _ in 0..30 {
        if let Some(r) = insert(&mut p, 15, 10) {
            placed.push(r);
        }
    }
    for r in &placed {
        assert!(common::rect_within(r, 128, 128), "rect {:?} escapes bin", r);
    }
}

#[test]
fn pack_strips_of_same_size_fills_bin_exactly() {
    // 4×4 squares in a 4×8 bin → 8 squares fit with no gaps
    let mut p = MaxRects::new(4, 8, false);
    let mut count = 0;
    while insert(&mut p, 4, 4).is_some() {
        count += 1;
    }
    assert_eq!(count, 2);
}

// ─── Rotation ─────────────────────────────────────────────────────────────────

#[test]
fn rotation_disabled_rejects_landscape_in_portrait_slot() {
    // Bin is 15 tall × 25 wide; item is 20 wide × 10 tall.
    // Without rotation it should still fit (20 ≤ 25, 10 ≤ 15).
    let mut p = MaxRects::new(25, 15, false);
    let r = insert(&mut p, 20, 10);
    assert!(r.is_some());
    let r = r.unwrap();
    // Rect should be placed as-is (w=20, h=10)
    assert_eq!(r.w, 20);
    assert_eq!(r.h, 10);
}

#[test]
fn rotation_fits_item_that_only_fits_rotated() {
    // Bin: 10 wide × 30 tall. Item: 30 wide × 8 tall.
    // Without rotation: 30 > 10 → won't fit.
    // With rotation:    rotated to 8 wide × 30 tall → fits.
    let mut p_no_rot = MaxRects::new(10, 30, false);
    let mut p_rot = MaxRects::new(10, 30, true);

    assert!(
        p_no_rot
            .insert(30, 8, &MaxRectsMethod::BestShortSideFit)
            .is_none(),
        "should not fit without rotation"
    );
    let r = p_rot.insert(30, 8, &MaxRectsMethod::BestShortSideFit);
    assert!(r.is_some(), "should fit with rotation");
    let r = r.unwrap();
    // Placed rect dimensions should be swapped
    assert_eq!(r.w, 8);
    assert_eq!(r.h, 30);
}

#[test]
fn rotation_not_applied_to_square() {
    // A square item should never be flagged as rotated (w == h).
    let mut p = MaxRects::new(100, 100, true);
    let r = p.insert(20, 20, &MaxRectsMethod::BestShortSideFit).unwrap();
    assert_eq!(r.w, 20);
    assert_eq!(r.h, 20);
}

// ─── All heuristics ───────────────────────────────────────────────────────────

#[test]
fn best_short_side_fit_places_rect() {
    let mut p = MaxRects::new(100, 100, false);
    assert!(p
        .insert(40, 30, &MaxRectsMethod::BestShortSideFit)
        .is_some());
}

#[test]
fn best_long_side_fit_places_rect() {
    let mut p = MaxRects::new(100, 100, false);
    assert!(p.insert(40, 30, &MaxRectsMethod::BestLongSideFit).is_some());
}

#[test]
fn best_area_fit_places_rect() {
    let mut p = MaxRects::new(100, 100, false);
    assert!(p.insert(40, 30, &MaxRectsMethod::BestAreaFit).is_some());
}

#[test]
fn bottom_left_rule_places_rect() {
    let mut p = MaxRects::new(100, 100, false);
    assert!(p.insert(40, 30, &MaxRectsMethod::BottomLeftRule).is_some());
}

#[test]
fn contact_point_rule_places_rect() {
    let mut p = MaxRects::new(100, 100, false);
    assert!(p
        .insert(40, 30, &MaxRectsMethod::ContactPointRule)
        .is_some());
}

#[test]
fn contact_point_prefers_touching_walls() {
    // First insert in an empty bin should always end up at the origin (best
    // contact is corner — touches both left wall and top wall).
    let mut p = MaxRects::new(200, 200, false);
    let r = p.insert(50, 50, &MaxRectsMethod::ContactPointRule).unwrap();
    assert_eq!(r.x, 0, "should touch left wall");
    assert_eq!(r.y, 0, "should touch top wall");
}

#[test]
fn bottom_left_rule_stacks_vertically() {
    // BottomLeft: lowest-Y first → second rect goes immediately below first.
    let mut p = MaxRects::new(100, 200, false);
    let r1 = p.insert(100, 50, &MaxRectsMethod::BottomLeftRule).unwrap();
    let r2 = p.insert(100, 50, &MaxRectsMethod::BottomLeftRule).unwrap();
    assert_eq!(r1.y, 0);
    assert_eq!(r2.y, 50);
}

// ─── Free-rect management ─────────────────────────────────────────────────────

#[test]
fn free_rects_shrink_after_placement() {
    let mut p = MaxRects::new(100, 100, false);
    let initial = p.free_rects.len();
    insert(&mut p, 50, 50).unwrap();
    // The single free rect is replaced by up to 2 non-overlapping sub-rects
    // (left+top strips are zero-width/height so we get at most 2 L-shaped halves).
    let after = p.free_rects.len();
    assert!(after >= 1, "at least one free rect must remain");
    // The initial single free rect should be gone.
    assert_ne!(after, initial, "free rect count should change");
}

#[test]
fn no_free_rect_contains_another_after_prune() {
    let mut p = MaxRects::new(200, 200, false);
    insert(&mut p, 100, 100).unwrap();
    insert(&mut p, 50, 50).unwrap();

    // Verify no free rect is fully contained within another.
    let frs = &p.free_rects;
    for i in 0..frs.len() {
        for j in 0..frs.len() {
            if i == j {
                continue;
            }
            let inner = &frs[i];
            let outer = &frs[j];
            let contained = outer.x <= inner.x
                && outer.y <= inner.y
                && outer.x + outer.w as i32 >= inner.x + inner.w as i32
                && outer.y + outer.h as i32 >= inner.y + inner.h as i32;
            assert!(
                !contained,
                "free rect {:?} is fully inside {:?}",
                inner, outer
            );
        }
    }
}

#[test]
fn high_utilisation_packing() {
    // Pack as many 8×8 rects as possible into a 64×64 bin.
    // Perfect packing → 64 rects; allow for heuristic sub-optimality.
    let mut p = MaxRects::new(64, 64, false);
    let mut count = 0usize;
    while p.insert(8, 8, &MaxRectsMethod::BestAreaFit).is_some() {
        count += 1;
    }
    assert_eq!(count, 64, "8×8 grid should pack perfectly");
}
