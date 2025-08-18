use std::io::{BufWriter};
use std::fs::{File};
use std::path::{PathBuf};

use clap::Parser;

mod target;
mod image;

use crate::image::PngFile;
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
    let mut img_file : PngFile = PngFile::from_path(img_path)?;
    img_file.inject(target_file.bytes(), save_path)?;

    Ok(())
}
