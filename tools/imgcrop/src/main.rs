// Dev helper: crop a PNG. usage: imgcrop in.png out.png x y w h
use std::fs::File;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (x, y, w, h): (usize, usize, usize, usize) =
        (a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap(), a[6].parse().unwrap());
    let dec = png::Decoder::new(File::open(&a[1]).unwrap());
    let mut r = dec.read_info().unwrap();
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).unwrap();
    let bpp = info.color_type.samples();
    let (iw, ih) = (info.width as usize, info.height as usize);
    let w = w.min(iw.saturating_sub(x));
    let h = h.min(ih.saturating_sub(y));
    let mut out = Vec::with_capacity(w * h * bpp);
    for row in y..y + h {
        let s = (row * iw + x) * bpp;
        out.extend_from_slice(&buf[s..s + w * bpp]);
    }
    let mut e = png::Encoder::new(File::create(&a[2]).unwrap(), w as u32, h as u32);
    e.set_color(info.color_type);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&out).unwrap();
    println!("{}x{} from {}x{}", w, h, iw, ih);
}
