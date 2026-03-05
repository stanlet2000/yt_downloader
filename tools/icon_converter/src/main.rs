use image::{GenericImageView, Rgba, RgbaImage, Pixel};
use std::path::Path;

fn main() {
    let input_path = Path::new("../../assets/icon.png");
    let output_path = Path::new("../../assets/icon.ico");

    println!("Reading PNG from {:?}", input_path);
    
    let img = image::open(input_path).expect("Failed to open image!");
    
    // Resize to 256x256 max as per ICO standards.
    let resized = img.resize_exact(256, 256, image::imageops::FilterType::Lanczos3);

    println!("Saving as ICO to {:?}", output_path);
    resized.save_with_format(output_path, image::ImageFormat::Ico).expect("Failed to save ICO!");
    
    println!("Conversion completed successfully!");
}
