use std::fs;
use std::path::PathBuf;
use std::io::Write;

use colored::Colorize;

pub struct TargetFile {
    _content_size : u32,
    _title_size : u16,
    bytes : Vec<u8>,
}

impl TargetFile {
    pub fn from_path(file_path : PathBuf) -> Result<Self, &'static str> {
        let mut file: Vec<u8>;
        let file_title;
        
        match file_path.file_name() {
            Some(res) => file_title = res.to_str().unwrap(),
            None => return Err("Could not read target file title."),
        }

        match fs::read(file_path.clone()) {
            Ok(res) => file = res,
            Err(_) => return Err("Could not read target file."),
        }

        let mut title_len : u16 = file_title.len().try_into().unwrap();
        let mut content_len : u32 = file.len().try_into().unwrap();

        let title_len_c = title_len;
        let content_len_c = content_len;

        for c in file_title.chars() {
            let char_byte : u8 = c as u8;
            file.push(char_byte);
        }
        
        for _ in 0..2 {
            let cur_byte : u8 = (title_len % 256).try_into().unwrap();
            file.insert(0, cur_byte);
            title_len /= 256;
        }
        
        for _ in 0..4 {
            let cur_byte : u8 = (content_len % 256).try_into().unwrap();
            file.insert(0, cur_byte);
            content_len /= 256;
        }

        Ok(
            Self {
                _content_size : content_len_c,
                bytes : file,
                _title_size : title_len_c,
            }
        )
    }

    pub fn from_bytes(path : PathBuf, bytes : &[u8]) {
        /* 
        for i in 0..16 {
            print!("{} ", bytes[i]);
        }
        */
        let mut content_size : u32 = 0;
        for i in 0..4 {
            let b = Self::read_byte(bytes, i*4);
            content_size *= 256;
            //println!("{}", b);
            content_size += b as u32;
        }

        let mut title_size : u16 = 0;
        for i in 4..6 {
            let b = Self::read_byte(bytes, i*4);
            title_size *= 256;
            title_size += b as u16;
        }

        println!("Extracting a payload of {} bytes, with {} bytes of content.", 
            content_size + title_size as u32 + 6,
            content_size
        );

        let mut file_contents : Vec<u8> = vec![];
        for i in 6..(6+content_size) {
            let byte = Self::read_byte(bytes, (i as usize)*4);
            file_contents.push(
                byte
            );
        }

        if path.is_dir() {
            let mut file_name : String = String::new(); 
            for i in (6+content_size)..(6+content_size+title_size as u32){
                let byte = Self::read_byte(bytes, (i as usize)*4);
                file_name.push(
                    byte as char
                );
            }
            let mut new_path = path.clone();
            new_path.push(file_name);
            let mut file = fs::File::create(new_path).unwrap();
            file.write_all(&file_contents.as_slice()).unwrap();
            
        } else {
            let mut file = fs::File::create(path).unwrap();
            file.write_all(&file_contents.as_slice()).unwrap();
        }
        println!(
           "\t{}", "Extracted!".green()
        );
        

    }

    pub fn bytes(&self) -> &Vec<u8> {
        return &self.bytes;
    }

    fn read_byte(arr : &[u8], start : usize) -> u8 {
        let mut byte : u8 = 0;
        for i in 0..4 {
            byte *= 4;
            byte += arr[start + i] % 4;
        }
        return byte;
    }
}