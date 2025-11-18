use std::{env::args, fs, io, sync::RwLockWriteGuard};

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

    //calculating row lenghth
    let bits_per_row = width * (bits_per_pixel as u32);
    let bytes_per_row_unpadded = (bits_per_row + 7) / 8;
    let bytes_per_row_padded = ((bytes_per_row_unpadded + 3) / 4) * 4;


    //30-33 compression, should be 0
    let compression = create_u32(&file, 30);

    if compression != 0 && bits_per_pixel != 16 {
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
        let palett_size = create_u32(&file, 46);
        let palett_size = if palett_size == 0 {2u32.pow(bits_per_pixel as u32)} else {palett_size};
        let palett_size = palett_size as usize;

        let mut palett = Vec::with_capacity(palett_size);
        for i in 0..palett_size {
            let byte_idx = 54 + i * 4;
            palett.push((
                file[byte_idx + 2],
                file[byte_idx + 1],
                file[byte_idx],
            ));
        }
        print_with_palette(&pixel_vec, bits_per_pixel, &palett);

    } else if bits_per_pixel == 16 {
        let mask = match compression {
            0 => (
                0b0111_1100_0000_0000_u16, //red
                0b0000_0011_1110_0000_u16, //green
                0b0000_0000_0001_1111_u16, //blue
            ),
            3=> (
                create_u16(&file, 54), //red
                create_u16(&file, 58), //green
                create_u16(&file, 62), //blue
            ),
            other => panic!("unexpected compression: {}", other),
        };

        print_16bit(&pixel_vec, width, &mask);
    } else {
        print_true_color(&pixel_vec, width, bits_per_pixel);
    }

    //only to not close the cmd after finishing the drawing
    let mut buff = String::new();
    io::stdin().read_line(&mut buff).expect("error");
    
}

fn print_16bit(pixels: &[&[u8]], width: u32, mask: &(u16, u16, u16)) {
    let mut image = String::new();
    let trailing_zeros = (mask.0.trailing_zeros(), mask.1.trailing_zeros(), mask.2.trailing_zeros());
    for row in pixels.iter() {
        for pixel_idx in 0..width as usize {
            let pixel = create_u16(&row, pixel_idx * 2);
            let r = (pixel & mask.0) >> trailing_zeros.0;
            let g = (pixel & mask.1) >> trailing_zeros.1;
            let b = (pixel & mask.2) >> trailing_zeros.2;
            image.push_str(&format!("\x1b[38;2;{};{};{}m██\x1b[0m", r, g, b));
        }
        image.push('\n');
    }

    println!("{}", image);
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

fn print_with_palette(pixels:&[&[u8]], bits_per_pixel: u16, palett: &[(u8, u8, u8)]) {
    let mut image = String::new();
    let compare_to = 0b1111_1111_u8 >> (8 - bits_per_pixel);
    for row in pixels.iter() {
        for byte in row.iter() {
            for shift in (0..8 / bits_per_pixel).rev() {
                let palett_idx = (byte >> shift & compare_to) as usize;
                image.push_str(&format!("\x1b[38;2;{};{};{}m██\x1b[0m", palett[palett_idx].0, palett[palett_idx].1, palett[palett_idx].2));
            }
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