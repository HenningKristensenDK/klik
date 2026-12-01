//! Long screenshot: stitches frames of a scrolled area into one tall image.
//!
//! Pure: no Windows calls, so `cargo test` covers it with synthetic images.
//! Each new frame is compared with the previous one. Rows that stay put at the
//! top and bottom (a fixed header or footer) are kept once. In the rows between,
//! the frame is matched against the previous frame to find how far the content
//! moved up, and only the rows that came into view are added.
//!
//! A strip at the right edge is left out of every comparison: a browser's
//! scrollbar lives there, and its thumb moves or fades on each step. Compared
//! with it, nearly every row looks changed, no overlap is found, and the same
//! content was added again and again (Henning's LinkedIn test, 2026.11.30).

/// One grab of the selected area: RGBA, `w * h * 4` bytes.
pub struct Frame {
    pub w: u32,
    pub h: u32,
    pub px: Vec<u8>,
}

/// What one new frame did to the long image.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The content moved up by this many rows, which were added.
    Added(u32),
    /// Nothing moved (end of the page, or the wheel went elsewhere).
    Same,
    /// No overlap with the previous frame was found. Nothing is added: adding
    /// the whole area again is how duplicates were made. The next frame is
    /// compared with this one.
    Lost,
    /// The image reached `max_h`; the rest is left out.
    Full,
}

/// Highest share of rows that may differ in an overlap (a blinking cursor,
/// a spinner) and still count as a match.
const TOLERANCE: f64 = 0.03;
/// Fewest rows with content an overlap needs before it is trusted.
const MIN_ROWS: usize = 6;

/// Pixels at the right edge left out of comparisons (the scrollbar). Wide
/// enough for a Windows scrollbar at 200 % scaling; none for narrow areas.
fn edge(w: u32) -> u32 {
    if w >= 200 {
        (w / 10).min(48)
    } else {
        0
    }
}

/// Whether two grabs of the area look the same, the scrollbar strip aside.
/// Used to tell that smooth scrolling has stopped.
pub fn same_view(a: &Frame, b: &Frame) -> bool {
    if a.w != b.w || a.h != b.h || a.px.len() != b.px.len() {
        return false;
    }
    let rb = a.w as usize * 4;
    let cmp = (a.w - edge(a.w)) as usize * 4;
    a.px.chunks_exact(rb).zip(b.px.chunks_exact(rb)).all(|(x, y)| x[..cmp] == y[..cmp])
}

pub struct Stitcher {
    w: u32,
    h: u32,
    first: Vec<u8>,
    last: Vec<u8>,
    /// Fixed rows at the top and bottom, found at the first scroll.
    fixed: Option<(u32, u32)>,
    /// Rows between header and footer, top to bottom.
    body: Vec<u8>,
    max_h: u32,
    full: bool,
}

impl Stitcher {
    /// Starts with the first frame. `max_h` caps the height of the result
    /// (a browser canvas cannot be taller than 32767 px).
    pub fn new(first: Frame, max_h: u32) -> Self {
        Stitcher {
            w: first.w,
            h: first.h,
            first: first.px.clone(),
            last: first.px,
            fixed: None,
            body: Vec::new(),
            max_h: max_h.max(first.h),
            full: false,
        }
    }

    /// Height of the long image so far.
    pub fn height(&self) -> u32 {
        match self.fixed {
            None => self.h,
            Some((top, bot)) => top + self.body_rows() + bot,
        }
    }

    /// The most recent frame, for the live view.
    pub fn last_frame(&self) -> &[u8] {
        &self.last
    }

    fn row_bytes(&self) -> usize {
        self.w as usize * 4
    }

    fn body_rows(&self) -> u32 {
        (self.body.len() / self.row_bytes()) as u32
    }

    fn row<'a>(&self, px: &'a [u8], y: u32) -> &'a [u8] {
        let rb = self.row_bytes();
        &px[y as usize * rb..(y as usize + 1) * rb]
    }

    /// The part of a row that is compared: all of it but the scrollbar strip.
    fn cmp_row<'a>(&self, px: &'a [u8], y: u32) -> &'a [u8] {
        &self.row(px, y)[..(self.w - edge(self.w)) as usize * 4]
    }

    /// Adds a frame of the same size as the first.
    pub fn push(&mut self, frame: Frame) -> Step {
        if frame.w != self.w || frame.h != self.h {
            return Step::Same;
        }
        if self.full {
            return Step::Full;
        }
        let cur = frame.px;
        if (0..self.h).all(|y| self.cmp_row(&self.last, y) == self.cmp_row(&cur, y)) {
            self.last = cur;
            return Step::Same;
        }

        let (top, bot) = match self.fixed {
            Some(f) => f,
            None => {
                // Rows equal at the same place in both frames: a fixed header
                // and footer. At most a third of the area each.
                let cap = self.h / 3;
                let top = (0..self.h).take_while(|&y| self.cmp_row(&self.last, y) == self.cmp_row(&cur, y)).count() as u32;
                let bot = (0..self.h).rev().take_while(|&y| self.cmp_row(&self.last, y) == self.cmp_row(&cur, y)).count() as u32;
                (top.min(cap), bot.min(cap))
            }
        };
        let band = self.h - top - bot;
        let cols = self.w - edge(self.w);
        let hp = row_hashes(&self.last, self.w, cols, top, band);
        let hc = row_hashes(&cur, self.w, cols, top, band);
        let info: Vec<bool> = (0..band).map(|i| !uniform(self.cmp_row(&cur, top + i))).collect();

        let shift = find_shift(&hp, &hc, &info);
        let d = match shift {
            Some(0) => {
                // Only a small part changed (a cursor, a spinner); nothing scrolled.
                self.last = cur;
                return Step::Same;
            }
            None => {
                // No overlap: add nothing rather than the same content again.
                self.last = cur;
                return Step::Lost;
            }
            Some(d) => d as u32,
        };
        if self.fixed.is_none() {
            self.fixed = Some((top, bot));
            let rb = self.row_bytes();
            self.body = self.first[top as usize * rb..(top + band) as usize * rb].to_vec();
        }
        let (add, step) = (d, Step::Added(d));
        // The rows that came into view: the bottom `add` rows of the band.
        let room = self.max_h.saturating_sub(self.height());
        let take = add.min(room);
        let rb = self.row_bytes();
        let from = (top + band - add) as usize * rb;
        self.body.extend_from_slice(&cur[from..from + take as usize * rb]);
        self.last = cur;
        if take < add {
            self.full = true;
            return Step::Full;
        }
        step
    }

    /// The long image: header from the first frame, the stitched body, and
    /// the footer from the last frame. Returns (width, height, RGBA).
    pub fn finish(self) -> (u32, u32, Vec<u8>) {
        let Some((top, bot)) = self.fixed else {
            // Nothing scrolled: the area as it was framed.
            return (self.w, self.h, self.first);
        };
        let rb = self.row_bytes();
        let h = self.height();
        let mut out = Vec::with_capacity(h as usize * rb);
        out.extend_from_slice(&self.first[..top as usize * rb]);
        out.extend_from_slice(&self.body);
        out.extend_from_slice(&self.last[(self.h - bot) as usize * rb..]);
        (self.w, h, out)
    }
}

/// A fast hash per row, for rows `top..top + n`, over the first `cols` pixels.
fn row_hashes(px: &[u8], w: u32, cols: u32, top: u32, n: u32) -> Vec<u64> {
    let rb = w as usize * 4;
    (top..top + n)
        .map(|y| {
            let row = &px[y as usize * rb..y as usize * rb + cols as usize * 4];
            let mut h: u64 = 0xcbf2_9ce4_8422_2325;
            let mut chunks = row.chunks_exact(8);
            for c in &mut chunks {
                h = (h.rotate_left(5) ^ u64::from_le_bytes(c.try_into().unwrap())).wrapping_mul(0x5851_f42d_4c95_7f2d);
            }
            for &b in chunks.remainder() {
                h = (h.rotate_left(5) ^ b as u64).wrapping_mul(0x5851_f42d_4c95_7f2d);
            }
            h
        })
        .collect()
}

/// A row of one colour says nothing about where it belongs.
fn uniform(row: &[u8]) -> bool {
    row.chunks_exact(4).all(|p| p == &row[..4])
}

/// How many rows the content moved up from `prev` to `cur`: the smallest
/// shift where the rows with content line up (within `TOLERANCE`). `Some(0)`
/// means it did not move. `None` means no overlap was found.
fn find_shift(prev: &[u64], cur: &[u64], info: &[bool]) -> Option<usize> {
    let n = cur.len();
    let mut best: Option<(usize, f64)> = None;
    for d in 0..n {
        let overlap = n - d;
        let rows = info[..overlap].iter().filter(|&&b| b).count();
        if rows < MIN_ROWS {
            break; // larger shifts only have fewer rows to compare
        }
        let allowed = (rows as f64 * TOLERANCE).floor() as usize;
        let mut miss = 0;
        for i in 0..overlap {
            if info[i] && cur[i] != prev[i + d] {
                miss += 1;
                if miss > allowed {
                    break;
                }
            }
        }
        if miss <= allowed {
            let score = miss as f64 / rows as f64;
            if score == 0.0 {
                return Some(d);
            }
            if best.is_none_or(|(_, s)| score < s) {
                best = Some((d, score));
            }
        }
    }
    best.map(|(d, _)| d)
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: u32 = 24;

    /// A colourful row that differs from every other row.
    fn page_row(y: u32) -> Vec<u8> {
        (0..W)
            .flat_map(|x| [(y * 131 % 251) as u8, ((x * 7 + y * 17) % 256) as u8, ((x * y + 3) % 256) as u8, 255])
            .collect()
    }

    fn solid_row(c: u8) -> Vec<u8> {
        [c, c, c, 255].repeat(W as usize)
    }

    /// The area showing page rows `off..off + h - top - bot`, with an optional
    /// fixed header (`top` rows) and footer (`bot` rows) drawn over it.
    fn frame(off: u32, h: u32, top: u32, bot: u32) -> Frame {
        let mut px = Vec::new();
        for y in 0..top {
            px.extend(solid_row(40 + y as u8)); // header: distinct dark rows
        }
        for y in 0..h - top - bot {
            px.extend(page_row(off + y));
        }
        for y in 0..bot {
            px.extend(solid_row(200 + y as u8));
        }
        Frame { w: W, h, px }
    }

    fn page(from: u32, to: u32) -> Vec<u8> {
        (from..to).flat_map(page_row).collect()
    }

    #[test]
    fn plain_scroll_adds_only_new_rows() {
        let mut s = Stitcher::new(frame(0, 60, 0, 0), 10_000);
        assert_eq!(s.push(frame(37, 60, 0, 0)), Step::Added(37));
        assert_eq!(s.push(frame(90, 60, 0, 0)), Step::Added(53));
        assert_eq!(s.push(frame(140, 60, 0, 0)), Step::Added(50));
        let (w, h, px) = s.finish();
        assert_eq!((w, h), (W, 200));
        assert_eq!(px, page(0, 200), "no doubled or missing rows");
    }

    #[test]
    fn sticky_header_and_footer_are_kept_once() {
        let (h, top, bot) = (80, 12, 6);
        let mut s = Stitcher::new(frame(0, h, top, bot), 10_000);
        assert_eq!(s.push(frame(20, h, top, bot)), Step::Added(20));
        assert_eq!(s.push(frame(45, h, top, bot)), Step::Added(25));
        let (_, out_h, px) = s.finish();
        let band = h - top - bot;
        assert_eq!(out_h, top + 45 + band + bot);
        let mut want = Vec::new();
        (0..top).for_each(|y| want.extend(solid_row(40 + y as u8)));
        want.extend(page(0, 45 + band));
        (0..bot).for_each(|y| want.extend(solid_row(200 + y as u8)));
        assert_eq!(px, want);
    }

    #[test]
    fn no_overlap_adds_nothing() {
        let mut s = Stitcher::new(frame(0, 40, 0, 0), 10_000);
        assert_eq!(s.push(frame(500, 40, 0, 0)), Step::Lost);
        let (_, h, px) = s.finish();
        assert_eq!(h, 40);
        assert_eq!(px, page(0, 40));
    }

    // ---- A browser area with a scrollbar at the right edge (LinkedIn, 2026.11.30) ----

    const BW: u32 = 300;
    const BAR: u32 = 14;

    /// A page row as wide as a browser area, scrollbar strip not included.
    fn wide_row(y: u32) -> Vec<u8> {
        (0..BW - BAR)
            .flat_map(|x| [(y * 131 % 251) as u8, ((x * 7 + y * 17) % 256) as u8, ((x * y + 3) % 256) as u8, 255])
            .collect()
    }

    /// The area at page offset `off`, with a scrollbar whose thumb sits at
    /// `thumb` (rows `thumb..thumb + 30`) and whose shade is `shade` (it fades).
    fn browser(off: u32, h: u32, thumb: u32, shade: u8) -> Frame {
        let mut px = Vec::new();
        for y in 0..h {
            px.extend(wide_row(off + y));
            let c = if (thumb..thumb + 30).contains(&y) { shade } else { 240 };
            px.extend([c, c, c, 255].repeat(BAR as usize));
        }
        Frame { w: BW, h, px }
    }

    #[test]
    fn a_moving_scrollbar_does_not_repeat_the_page() {
        let h = 120;
        let mut s = Stitcher::new(browser(0, h, 0, 120), 10_000);
        // The page scrolls and the thumb moves down with it.
        assert_eq!(s.push(browser(50, h, 20, 120)), Step::Added(50));
        assert_eq!(s.push(browser(100, h, 40, 120)), Step::Added(50));
        // End of the page: the content stays, the thumb fades out step by step.
        for shade in [160, 200, 235] {
            assert_eq!(s.push(browser(100, h, 40, shade)), Step::Same, "the page did not move");
        }
        let (w, out_h, px) = s.finish();
        assert_eq!((w, out_h), (BW, 220), "the page once, no copies");
        for y in 0..out_h {
            let row = &px[(y * BW * 4) as usize..((y * BW + BW - BAR) * 4) as usize];
            assert_eq!(row, &wide_row(y)[..], "row {y}");
        }
    }

    #[test]
    fn same_view_ignores_the_scrollbar() {
        assert!(same_view(&browser(10, 60, 0, 120), &browser(10, 60, 20, 200)));
        assert!(!same_view(&browser(10, 60, 0, 120), &browser(11, 60, 0, 120)));
    }

    #[test]
    fn end_of_page_and_small_changes_add_nothing() {
        let mut s = Stitcher::new(frame(0, 60, 0, 0), 10_000);
        assert_eq!(s.push(frame(30, 60, 0, 0)), Step::Added(30));
        assert_eq!(s.push(frame(30, 60, 0, 0)), Step::Same, "end of the page");
        // A blinking cursor: one row changes, nothing scrolls.
        let mut blink = frame(30, 60, 0, 0);
        blink.px[20 * W as usize * 4] ^= 0xff;
        assert_eq!(s.push(blink), Step::Same);
        assert_eq!(s.finish().1, 90);
    }

    #[test]
    fn blank_rows_do_not_fool_the_match() {
        // A page with white gaps between blocks of text.
        let row = |y: u32| if (y / 10) % 2 == 0 { page_row(y) } else { solid_row(255) };
        let fr = |off: u32| Frame { w: W, h: 50, px: (off..off + 50).flat_map(row).collect() };
        let mut s = Stitcher::new(fr(0), 10_000);
        assert_eq!(s.push(fr(23)), Step::Added(23));
        let (_, h, px) = s.finish();
        assert_eq!(h, 73);
        assert_eq!(px, (0..73).flat_map(row).collect::<Vec<u8>>());
    }

    #[test]
    fn height_is_capped() {
        let mut s = Stitcher::new(frame(0, 60, 0, 0), 100);
        assert_eq!(s.push(frame(30, 60, 0, 0)), Step::Added(30));
        assert_eq!(s.push(frame(60, 60, 0, 0)), Step::Full);
        assert_eq!(s.push(frame(90, 60, 0, 0)), Step::Full);
        let (_, h, px) = s.finish();
        assert_eq!(h, 100);
        assert_eq!(px, page(0, 100));
    }
}
