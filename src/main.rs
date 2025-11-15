use std::{fs, io};

fn main() {
    //read row bytes of the bitmap
    let file = fs::read("D:/BMP/Smile.bmp").expect("error reading the file");

    //handle BMP File header:
    
    //0-1: extension identifier
    if &file[0..=1] != b"BM" {
        panic!("unexpected file format!");
    }

    //10-13: shows the 0 based index of the first pixel data (u32, little-endian)
    let start_at: u32 = create_u32(&file, 10);
    
    //////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

    //handle DIB header:
    //header size:
    let header_size = create_u32(&file, 14);
    if header_size != 40 {panic!("unexpected header DIB header!")}

    //image size:
    let width = create_u32(&file, 18);
    let height = create_i32(&file, 22);

    //28-29 bits/pixel, should be 1
    let bits_per_pixel = create_u16(&file, 28);

    //calculating row lenghth
    let bits_per_row = width * (bits_per_pixel as u32);
    let bytes_per_row_unpadded = (bits_per_row + 7) / 8;
    let bytes_per_row_padded = ((bytes_per_row_unpadded + 3) / 4) * 4;


    //30-33 compression, should be 0
    let compression = create_u32(&file, 30);

    if compression != 0 {
        panic!("unexpected compression!");
    }
    
    //34-37 size of pixel array in bytes
    let pixel_array_size = create_u32(&file, 34);

    if start_at + pixel_array_size > file.len() as u32 {
        panic!("something's wrong with the file!");
    }

    let color0 = "##";
    let color1 = "  ";
    //////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

    //get each row of the image from top to bottom:
    let mut image = vec![];
    let row_count = height.abs() as u32;
    for row_num in 0..row_count {
        let row_start = (start_at + row_num * bytes_per_row_padded) as usize;
        let row_end = row_start + (bytes_per_row_unpadded as usize);
        let row = &file[row_start..row_end];
        image.push(row);
    }

    if height > 0 {
        image.reverse();
    }


    //render image:
    let last_bits = bits_per_row as usize % 8;
    let last_bits = if last_bits == 0 {8} else {last_bits};
    println!("{}", last_bits);
    for row in &image {
        let mut bytes = row.iter();
        let last_byte = bytes.next_back();
        for byte in bytes {
            render_byte(byte, color0, color1, 8);
        }
        if let Some(byte) = last_byte {
            render_byte(byte, color0, color1, last_bits);
        }
        println!();
    }

    println!("palette: 0: {}, 1: {}", color0, color1);

    let mut buff = String::new();
    io::stdin().read_line(&mut buff).expect("error");    
}

fn render_byte(byte: &u8, color0: &str, color1: &str, last_bit: usize) {
    for i in 0..last_bit {
        if ((byte << i) & 0b10000000) == 0b10000000 {
            print!("{}", color1);
        } else {
            print!("{}", color0);
        }
    }
}

fn create_u16(list: &[u8], start_at: usize) -> u16 {
    (list[start_at] as u16) | ((list[start_at + 1] as u16) << 8)
}

fn create_u32(list: &[u8], start_at: usize) -> u32 {
    (list[start_at] as u32) | ((list[start_at + 1] as u32) << 8) | ((list[start_at + 2] as u32) << 16) | ((list[start_at + 3] as u32) << 24)
}

fn create_i32(list: &[u8], start_at: usize) -> i32 {
    (list[start_at] as i32) | ((list[start_at + 1] as i32) << 8) | ((list[start_at + 2] as i32) << 16) | ((list[start_at + 3] as i32) << 24)
}