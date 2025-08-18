use std::io::{BufWriter};
use std::fs::{File};
use std::path::{PathBuf};

use clap::Parser;

mod target;

use crate::target::TargetFile;

#[derive(Debug, Parser)]
struct Args {
    #[clap(long, short)]
    image_path: PathBuf,
    #[clap(long, short)]
    target_path: PathBuf,
    #[clap(long, short)]
    save_path: PathBuf,
    #[clap(long, short, action)]
    extract : bool,
}


fn main() -> Result<(), &'static str> {
    let args = Args::parse();

    let img_path = args.image_path;
    let target_path = args.target_path;
    let save_path = args.save_path;
    let extract_mode = args.extract;
    println!("{}", extract_mode);
    let target_file : TargetFile = TargetFile::from_path(target_path)?;
    println!("{:?}", target_file.bytes());
    
    let file : File;

    match File::open(img_path) {
        Ok(res) => file = res,
        Err(_) => {return Err("Failed to open file")}
    }

    let decoder = png::Decoder::new(file);

    let mut reader = decoder.read_info().unwrap();


    let mut buf = vec![0; reader.output_buffer_size()];
    // Read the next frame. An APNG might contain multiple frames.
    let info = reader.next_frame(&mut buf).unwrap();
    // Grab the bytes of the image.
    let bytes = &buf[..info.buffer_size()];
    // Inspect more details of the last read frame.
    let in_animation = reader.info().frame_control.is_some();

    if in_animation {
        return Err("Animated PNGs are not supported.");
    }
    let img_info = reader.info();

    if extract_mode {
        TargetFile::from_bytes(save_path, bytes.iter().as_slice());
        return Ok(());
    }

    let target_data = target_file.bytes();

    let mut new_data : Vec<u8> = vec![];

    for i in 0..target_data.len(){
        let mut b = *target_data.get(i).unwrap();
        //print!("{} ", b);
        for j in 0..4 {
            let img_byte_index = 4*i+j;
            let mut img_byte = bytes[img_byte_index] / 4 * 4;

            let data_processing_mask = (2 as u8).pow(8-(j as u32 + 1)*2);
            let data_bits = b / data_processing_mask;
            //print!("bits: {} ", data_bits);
            b = b % data_processing_mask;
            img_byte += data_bits;

            new_data.push(img_byte);
            //print!("{} ", img_byte);
        }
        //print!("\n");
    }

    for i in (4*target_data.len())..bytes.len() {
        new_data.push(
            bytes[i]
        )
    }


    let file = File::create(save_path).unwrap();
    let ref mut w = BufWriter::new(file);

    let mut encoder = png::Encoder::new(w, img_info.width, img_info.height); // Width is 2 pixels and height is 1.
    encoder.set_color(img_info.color_type);
    encoder.set_depth(img_info.bit_depth);
    /* 
    encoder.set_source_gamma(img_info.source_gamma.unwrap()); // 1.0 / 2.2, scaled by 100000
    let source_chromaticities =   // Using unscaled instantiation here
        img_info.source_chromaticities.unwrap();
    encoder.set_source_chromaticities(source_chromaticities);
    */
    let mut writer = encoder.write_header().unwrap();

    writer.write_image_data(&new_data).unwrap(); // Save
    println!("Wrote data to file.");
    Ok(())
}
