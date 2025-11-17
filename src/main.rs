use std::{env::args, fs, io};

fn main() {
    let mut args = args();
    args.next();
    let path = args.next().unwrap_or_else(|| panic!("not argument!"));

    //read row bytes of the bitmap
    let file = fs::read(&path).expect("error reading the file");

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
    if header_size != 40 {panic!("unexpected DIB header!")}

    //image size:
    let width = create_u32(&file, 18);
    let height = create_i32(&file, 22);

    //28-29 bits/pixel, should be 1
    let bits_per_pixel = create_u16(&file, 28);
    if bits_per_pixel != 24 && 
    bits_per_pixel != 32 &&
    bits_per_pixel != 1 {
        panic!("unexpected bit/pixel count");
    }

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

    //////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////////

    //get each row of the image from top to bottom:
    let mut pixel_vec = vec![];
    let row_count = height.abs() as u32;
    for row_num in 0..row_count {
        let row_start = (start_at + row_num * bytes_per_row_padded) as usize;
        let row_end = row_start + (bytes_per_row_unpadded as usize);
        let row = &file[row_start..row_end];
        pixel_vec.push(row);
    }

    if height > 0 {
        pixel_vec.reverse();
    }



    //render image:
    if bits_per_pixel <= 8 {
        
    } else {
        print_true_color(&pixel_vec, width, bits_per_pixel);
    }

    //only to not close the cmd after finishing the drawing
    let mut buff = String::new();
    io::stdin().read_line(&mut buff).expect("error");
    
}

fn print_true_color(pixels:&[&[u8]], width: u32, bits_per_pixel: u16) {
    let mut image = String::new();
    for row in pixels.iter() {
        for i in 0..width as u16 {
            let byte_idx = (i * bits_per_pixel / 8) as usize;
            let r = row[byte_idx + 2];
            let g = row[byte_idx + 1];
            let b = row[byte_idx];
            image.push_str(&format!("\x1b[38;2;{};{};{}m██\x1b[0m", r, g, b));
        }
        image.push('\n');
    }

    println!("{}", image);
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