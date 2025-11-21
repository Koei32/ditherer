#![warn(clippy::all)]

use image::{self, ExtendedColorType, ImageBuffer, Luma, open, save_buffer};

fn floyd_steinberg(filename: &str, threshold: f32){
    let img: ImageBuffer<Luma<u8>, Vec<u8>> = open("./src/img/".to_string() + filename)
        .expect("error opening file")
        .into_luma8();
    let (w,h) = (img.width() as usize, img.height() as usize);
    let mut bytes: Vec<f32> = img.into_raw()
        .iter()
        .map(|num| *num as f32)
        .collect();
    let size: usize = bytes.len();
    
    for p in 0..size{
        let m: [(usize, f32); 4] = [(1, 7.0), (w - 1, 3.0), (w, 5.0), (w+1, 1.0)];
        let pixel: f32 = if bytes[p] > threshold { 255.0 } else { 0.0 };
        let err: f32  = bytes[p] - pixel;
        bytes[p] = pixel.round();

        for offset in m {
            let index = p + offset.0;
            if Option::is_some(&bytes.get(index)){
                bytes[index] = (bytes[index] + (err * offset.1 / 16.0 ).round()).clamp(0.0, 255.0);
            }
        }
    }

    let bytes: Vec<u8> = bytes.into_iter().map(|num| num as u8).collect();
    save_buffer(format!("./src/img/floydsteinberg_{threshold}.bmp"), &bytes, w as u32, h as u32, ExtendedColorType::L8).expect("save error");
}

fn atkinson(filename: &str, threshold: f32){
    let img = image::open(String::from("./src/img/") + filename).expect("error opening file").into_luma8();
    let (w,h) = (img.width() as usize, img.height() as usize);
    let mut bytes: Vec<f32> = img.into_raw()
                                .iter()
                                .map(|num| *num as f32)
                                .collect();
    let size = bytes.len();

    for p in 0..size{
        let m: [usize; 6] = [1, 2, w-1, w, w+1, 2*w];
        
        let pixel: f32 = if bytes[p] > threshold { 255.0 } else { 0.0 };
        let err: f32  = bytes[p] - pixel;
        bytes[p] = pixel.round();

        for offset in m {
            let index = p + offset;
            if Option::is_some(&bytes.get(index)){
                bytes[index] = (bytes[index] + (err / 8.0 ).round()).clamp(0.0, 255.0);
            }
        }
    }
    let bytes: Vec<u8> = bytes.into_iter().map(|num| num as u8).collect();
    
    save_buffer(format!("./src/img/atkinson_{threshold}.bmp"), &bytes, w as u32, h as u32, ExtendedColorType::L8).expect("save error");
}

fn main() {
    floyd_steinberg("professional.png", 128.0);
    atkinson("professional.png", 128.0);
}
