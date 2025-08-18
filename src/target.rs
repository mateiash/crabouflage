use std::fs;
use std::path::PathBuf;

pub struct TargetFile {
    content_size : u32,
    title_size : u16,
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
                content_size : content_len_c,
                bytes : file,
                title_size : title_len_c,
            }
        )
    }

    pub fn bytes(&self) -> &Vec<u8> {
        return &self.bytes;
    }
}