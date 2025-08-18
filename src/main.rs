use std::path::{PathBuf};

use clap::{Parser, Subcommand};

mod target;
mod image;

use crate::image::PngFile;
use crate::target::TargetFile;

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Inject a payload into an image
    Embed {
        /// Path of the image to inject into
        image_path: PathBuf,
        /// Path of the payload
        payload_path: PathBuf,
        /// Path for the resulting file
        output_path: PathBuf,
    },
    /// Extract payload from an image
    Extract {
        /// Path of the image to extract from
        image_path: PathBuf,
        /// Path for the extracted file
        output_path: PathBuf,
    },
}

fn main() -> Result<(), &'static str> {
    let cli = Cli::parse();

    let img_path: PathBuf;
    let save_path;
    let mut extract_mode = false;

    let target_path;
    match cli.command {
        Command::Embed{image_path, payload_path, output_path} => {
            img_path = image_path;
            save_path = output_path;
            target_path = payload_path;
        },
        Command::Extract{image_path, output_path} => {
            img_path = image_path;
            target_path = PathBuf::new();
            save_path = output_path;
            extract_mode = true;
        }
    }

    if img_path.extension().unwrap() != "png" {
        return Err(
            "Please provide a png file as the input file."
        );
    }

    let mut img_file : PngFile = PngFile::from_path(img_path)?;

    if extract_mode {
        img_file.extract(save_path)?;
        return Ok(());
    }

    
    let target_file : TargetFile = TargetFile::from_path(target_path)?;
    img_file.inject(target_file.bytes(), save_path)?;

    Ok(())
}
