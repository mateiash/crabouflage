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
    #[clap(long, short, default_missing_value = None)]
    target_path: Option<PathBuf>,
    #[clap(long, short)]
    save_path: PathBuf,
    #[clap(long, short, action)]
    extract : bool,
}


fn main() -> Result<(), &'static str> {
    let args = Args::parse();

    let img_path = args.image_path;
    let save_path = args.save_path;
    let extract_mode = args.extract;
    println!("{}", extract_mode);

    let mut img_file : PngFile = PngFile::from_path(img_path)?;

    if extract_mode {
        img_file.extract(save_path)?;
        return Ok(());
    }

    let target_path = args.target_path.unwrap();
    let target_file : TargetFile = TargetFile::from_path(target_path)?;
    img_file.inject(target_file.bytes(), save_path)?;

    Ok(())
}
