// The executable, window and tray share this cut-out play mark.
pub fn glyph(size: i32, active: bool) -> Vec<u8> {
    let mut rgba = Vec::new();
    for y in 0..size {
        for x in 0..size {
            let mut px = [0u32; 4];
            for v in 0..4 {
                for u in 0..4 {
                    let a = (x * 4 + u) as f32 * 25.0 / size as f32;
                    let b = (y * 4 + v) as f32 * 25.0 / size as f32;
                    if ((a - 50.).abs() - 25.).max(0.).powi(2)
                        + ((b - 50.).abs() - 25.).max(0.).powi(2)
                        > 23. * 23.
                    {
                        continue;
                    }
                    let stripe = a + 0.32 * (b - 50.);
                    let mark = ((19.0..30.5).contains(&stripe) && (25.0..75.).contains(&b))
                        || (stripe > 39.0
                            && a < 82. - (b - 50.).abs() * 1.45
                            && (25.0..75.).contains(&b));
                    let c = if mark {
                        [255, 255, 255]
                    } else if active {
                        [255, 88, 84]
                    } else {
                        [143, 119, 255]
                    };
                    for i in 0..3 {
                        px[i] += c[i];
                    }
                    px[3] += 1;
                }
            }
            let n = px[3].max(1);
            rgba.extend([
                (px[0] / n) as u8,
                (px[1] / n) as u8,
                (px[2] / n) as u8,
                (px[3] * 255 / 16) as u8,
            ]);
        }
    }
    rgba
}
