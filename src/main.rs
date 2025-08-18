use std::path::{PathBuf};

use clap::Parser;

mod target;
mod image;

use crate::image::PngFile;
use crate::target::TargetFile;

#[derive(Debug, Parser)]
struct Args {
    /// If not included, inject data into the file.
    /// If included, extract data previously injected into the file.
    #[clap(long, short, action)]
    extract : bool,
    /// File to inject to or to extract from.
    #[clap(long, short)]
    image_path: PathBuf,
    /// File to be injected, only needs to be provided when the extract flag is not included.
    #[clap(long, short, default_missing_value = None)]
    target_path: Option<PathBuf>,
    /// Location/file for storing the result of the operation.
    #[clap(long, short)]
    save_path: PathBuf,

}


fn main() -> Result<(), &'static str> {
    let args = Args::parse();

    let img_path = args.image_path;
    let save_path = args.save_path;
    let extract_mode = args.extract;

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
