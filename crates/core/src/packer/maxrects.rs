use crate::packer::types::{MaxRectsMethod, Rect};

pub struct MaxRects {
    pub bin_w: u32,
    pub bin_h: u32,
    pub allow_rotation: bool,
    pub free_rects: Vec<Rect>,
    pub used_rects: Vec<Rect>,
}

impl MaxRects {
    pub fn new(w: u32, h: u32, allow_rotation: bool) -> Self {
        let free_rects = vec![Rect { x: 0, y: 0, w, h }];
        Self {
            bin_w: w,
            bin_h: h,
            allow_rotation,
            free_rects,
            used_rects: Vec::new(),
        }
    }

    pub fn insert(&mut self, w: u32, h: u32, method: &MaxRectsMethod) -> Option<Rect> {
        let (best_rect, rotated) = self.find_best_placement(w, h, method)?;

        let placed = if rotated {
            Rect {
                x: best_rect.x,
                y: best_rect.y,
                w: h,
                h: w,
            }
        } else {
            Rect {
                x: best_rect.x,
                y: best_rect.y,
                w,
                h,
            }
        };

        self.place_rect(&placed);
        Some(placed)
    }

    fn find_best_placement(&self, w: u32, h: u32, method: &MaxRectsMethod) -> Option<(Rect, bool)> {
        let mut best_score1 = i64::MAX;
        let mut best_score2 = i64::MAX;
        let mut best_rect: Option<Rect> = None;
        let mut best_rotated = false;

        for free in &self.free_rects {
            // Normal orientation
            if free.w >= w && free.h >= h {
                let (s1, s2) = self.score(free, w, h, method);
                if s1 < best_score1 || (s1 == best_score1 && s2 < best_score2) {
                    best_score1 = s1;
                    best_score2 = s2;
                    best_rect = Some(Rect {
                        x: free.x,
                        y: free.y,
                        w,
                        h,
                    });
                    best_rotated = false;
                }
            }
            // Rotated orientation
            if self.allow_rotation && w != h && free.w >= h && free.h >= w {
                let (s1, s2) = self.score(free, h, w, method);
                if s1 < best_score1 || (s1 == best_score1 && s2 < best_score2) {
                    best_score1 = s1;
                    best_score2 = s2;
                    best_rect = Some(Rect {
                        x: free.x,
                        y: free.y,
                        w: h,
                        h: w,
                    });
                    best_rotated = true;
                }
            }
        }

        best_rect.map(|r| (r, best_rotated))
    }

    fn score(&self, free: &Rect, w: u32, h: u32, method: &MaxRectsMethod) -> (i64, i64) {
        match method {
            MaxRectsMethod::BestShortSideFit => {
                let leftover_x = free.w as i64 - w as i64;
                let leftover_y = free.h as i64 - h as i64;
                let short = leftover_x.min(leftover_y);
                let long = leftover_x.max(leftover_y);
                (short, long)
            }
            MaxRectsMethod::BestLongSideFit => {
                let leftover_x = free.w as i64 - w as i64;
                let leftover_y = free.h as i64 - h as i64;
                let short = leftover_x.min(leftover_y);
                let long = leftover_x.max(leftover_y);
                (long, short)
            }
            MaxRectsMethod::BestAreaFit => {
                let area_fit = free.w as i64 * free.h as i64 - w as i64 * h as i64;
                let leftover_x = free.w as i64 - w as i64;
                let leftover_y = free.h as i64 - h as i64;
                let short = leftover_x.min(leftover_y);
                (area_fit, short)
            }
            MaxRectsMethod::BottomLeftRule => {
                let top_y = free.y as i64 + h as i64;
                (top_y, free.x as i64)
            }
            MaxRectsMethod::ContactPointRule => {
                let contact = self.contact_point_score(free.x, free.y, w, h);
                (-contact, 0)
            }
        }
    }

    fn contact_point_score(&self, x: i32, y: i32, w: u32, h: u32) -> i64 {
        let mut score: i64 = 0;
        let right = x + w as i32;
        let bottom = y + h as i32;

        if x == 0 || right == self.bin_w as i32 {
            score += h as i64;
        }
        if y == 0 || bottom == self.bin_h as i32 {
            score += w as i64;
        }

        for used in &self.used_rects {
            let ur = used.x + used.w as i32;
            let ub = used.y + used.h as i32;

            if used.x == right || ur == x {
                score += common_interval_len(y, bottom, used.y, ub);
            }
            if used.y == bottom || ub == y {
                score += common_interval_len(x, right, used.x, ur);
            }
        }
        score
    }

    fn place_rect(&mut self, placed: &Rect) {
        let mut i = 0;
        while i < self.free_rects.len() {
            if rects_overlap(&self.free_rects[i], placed) {
                let free = self.free_rects[i].clone();
                let new_rects = split_rect(&free, placed);
                self.free_rects.remove(i);
                for r in new_rects {
                    self.free_rects.push(r);
                }
            } else {
                i += 1;
            }
        }
        self.prune_free_rects();
        self.used_rects.push(placed.clone());
    }

    fn prune_free_rects(&mut self) {
        let n = self.free_rects.len();
        let mut to_remove = vec![false; n];
        for (i, _) in self.free_rects.iter().enumerate() {
            for j in 0..n {
                if i == j {
                    continue;
                }
                if rect_contains(&self.free_rects[j], &self.free_rects[i]) {
                    to_remove[i] = true;
                    break;
                }
            }
        }
        let mut idx = 0;
        self.free_rects.retain(|_| {
            let keep = !to_remove[idx];
            idx += 1;
            keep
        });
    }
}

fn rects_overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w as i32
        && a.x + a.w as i32 > b.x
        && a.y < b.y + b.h as i32
        && a.y + a.h as i32 > b.y
}

fn rect_contains(outer: &Rect, inner: &Rect) -> bool {
    outer.x <= inner.x
        && outer.y <= inner.y
        && outer.x + outer.w as i32 >= inner.x + inner.w as i32
        && outer.y + outer.h as i32 >= inner.y + inner.h as i32
}

fn split_rect(free: &Rect, placed: &Rect) -> Vec<Rect> {
    let mut result = Vec::new();

    // Left strip
    if placed.x > free.x {
        let r = Rect {
            x: free.x,
            y: free.y,
            w: (placed.x - free.x) as u32,
            h: free.h,
        };
        if r.w > 0 && r.h > 0 {
            result.push(r);
        }
    }

    // Right strip
    let placed_right = placed.x + placed.w as i32;
    let free_right = free.x + free.w as i32;
    if placed_right < free_right {
        let r = Rect {
            x: placed_right,
            y: free.y,
            w: (free_right - placed_right) as u32,
            h: free.h,
        };
        if r.w > 0 && r.h > 0 {
            result.push(r);
        }
    }

    // Top strip (above placed)
    if placed.y > free.y {
        let r = Rect {
            x: free.x,
            y: free.y,
            w: free.w,
            h: (placed.y - free.y) as u32,
        };
        if r.w > 0 && r.h > 0 {
            result.push(r);
        }
    }

    // Bottom strip (below placed)
    let placed_bottom = placed.y + placed.h as i32;
    let free_bottom = free.y + free.h as i32;
    if placed_bottom < free_bottom {
        let r = Rect {
            x: free.x,
            y: placed_bottom,
            w: free.w,
            h: (free_bottom - placed_bottom) as u32,
        };
        if r.w > 0 && r.h > 0 {
            result.push(r);
        }
    }

    result
}

fn common_interval_len(a_start: i32, a_end: i32, b_start: i32, b_end: i32) -> i64 {
    let start = a_start.max(b_start);
    let end = a_end.min(b_end);
    if end > start {
        (end - start) as i64
    } else {
        0
    }
}
