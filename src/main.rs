use std::io::Error;
use std::fs::File;
use std::path::PathBuf;

use clap::Parser;

mod target;

use crate::target::TargetFile;

#[derive(Debug, Parser)]
struct Args {
    #[clap(short)]
    image_path: PathBuf,
    #[clap(short)]
    target_path: PathBuf,
}


fn main() -> Result<(), &'static str> {
    let args = Args::parse();

    let img_path = args.image_path;
    let target_path = args.target_path;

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
    let val = img_info.bits_per_pixel();
    println!("{:?}", val);

    for i in 0..100 {
        println!("Pixel {}", i);
        for j in 0..4 {
            //print!("{}, ", bytes[i*4 + j]);
        }
        //print!("\n");
    }

    Ok(())
}
