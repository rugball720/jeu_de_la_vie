const WIDTH: usize = 1500;
const HEIGHT: usize = 900;

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | (b as u32)
}

fn set_pixel(buf: &mut [u32], x: usize, y: usize, couleur: u32) {
    if x < WIDTH && y < HEIGHT {
        buf[y * WIDTH + x] = couleur;
    }
}

pub(crate) fn rectangle(buf: &mut [u32], x: usize, y: usize, w: usize, h: usize, couleur: u32) {
    for j in y..(y + h) {
        for i in x..(x + w) {
            set_pixel(buf, i, j, couleur);
        }
    }
}
