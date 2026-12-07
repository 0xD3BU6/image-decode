use base64::{engine::general_purpose, prelude::*};
use image::load_from_memory;
use std::fs;

use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Img1,
    Img2,
    Img3,
}

fn main() {
    println!("Hello, world!");

    let args = Args::parse();
    match args.command {
        Commands::Img1 => {
            match fs::read_to_string("/home/dazai/imp.txt") {
                Ok(datd) => {
                    let decode_image = datd.split(',').nth(1).expect("Inavlid uri");
                    let image_byte = general_purpose::STANDARD.decode(decode_image).unwrap();
                    let img = load_from_memory(&image_byte).unwrap();
                    img.save("decoded.jpg").unwrap();
                }
                Err(e) => println!("{:?}", e),
            };
        }
        Commands::Img2 => {
            match fs::read_to_string("/home/dazai/imp1.txt") {
                Ok(datd) => {
                    let decode_image = datd.split(',').nth(1).expect("Inavlid uri");
                    let image_byte = general_purpose::STANDARD.decode(decode_image).unwrap();
                    let img = load_from_memory(&image_byte).unwrap();
                    match img.save("decoded.jpg") {
                        Ok(data) => data,
                        Err(e) => println!("{:?}", e),
                    };
                }
                Err(e) => println!("{:?}", e),
            };
        }
        Commands::Img3 => {
            match fs::read_to_string("/home/dazai/imp2.txt") {
                Ok(datd) => {
                    let decode_image = datd.split(',').nth(1).expect("Inavlid uri");
                    let image_byte = general_purpose::STANDARD.decode(decode_image).unwrap();
                    let img = load_from_memory(&image_byte).unwrap();
                    img.save("decoded.jpg").unwrap();
                }
                Err(e) => println!("{:?}", e),
            };
        }
    }
}
