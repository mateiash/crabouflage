use std::{fmt::format, path::PathBuf};
use std::fs::File;
use std::io::BufWriter;

use colored::Colorize;

use png::{Reader};

use crate::target::TargetFile;

pub struct PngFile {
    reader : Reader<File>,
}

impl PngFile {
    pub fn from_path(path : PathBuf) -> Result<Self, &'static str> {
        let file : File;

        match File::open(path) {
            Ok(res) => file = res,
            Err(_) => {return Err("Failed to open file.")}
        }

        let decoder = png::Decoder::new(file);
        let reader = decoder.read_info().unwrap();

        Ok(
            Self {
                reader : reader,
            }
        )
    }

    pub fn inject(&mut self, data : &[u8], save_path : PathBuf) -> Result<(), &'static str>{
        let mut buf = vec![0; self.reader.output_buffer_size()];
        let info = self.reader.next_frame(&mut buf).unwrap();
        let bytes = &buf[..info.buffer_size()];
        let in_animation = self.reader.info().frame_control.is_some();

        if data.len() * 4 > buf.len() {
            eprintln!("{}",
                format!("Must inject {} bytes in {} bytes of pixel data.\nThere need to be at least 4 times as many pixel bytes as injection bytes.", data.len(), buf.len()).red().bold()
            );
            return Err("Provided data is to big to be contained by the image file.")
        }

        if in_animation {
            return Err("Animated PNGs are not supported.");
        }
        let img_info = self.reader.info();

        let mut new_data : Vec<u8> = vec![];

        for i in 0..data.len(){
            let mut b = *data.get(i).unwrap();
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

        for i in (4*data.len())..bytes.len() {
            new_data.push(
                bytes[i]
            )
        }

        let file = File::create(save_path).unwrap();
        let ref mut w = BufWriter::new(file);

        let mut encoder = png::Encoder::new(w, img_info.width, img_info.height);
        encoder.set_color(img_info.color_type);
        encoder.set_depth(img_info.bit_depth);

        let mut writer = encoder.write_header().unwrap();

        writer.write_image_data(&new_data).unwrap();
        println!(
            "{}",
            format!("Wrote data to file. (total payload of {} bytes)",
            data.len()).green()
        );

        Ok(())
    }

    pub fn extract(&mut self, save_path : PathBuf) -> Result<(), &'static str> {
        let mut buf = vec![0; self.reader.output_buffer_size()];
        let info = self.reader.next_frame(&mut buf).unwrap();
        let bytes = &buf[..info.buffer_size()];
        let in_animation = self.reader.info().frame_control.is_some();

        if in_animation {
            return Err("Animated PNGs are not supported.");
        }
        
        TargetFile::from_bytes(save_path, bytes);

        Ok(())
    }
}