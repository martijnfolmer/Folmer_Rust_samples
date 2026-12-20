#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(unused_variables)]

use std::collections::HashMap;
use std::hash::RandomState;
use std::time::{Instant, Duration};

// General in lib.rs
use helpers::{greet, add_numbers};

// Read/write crate
use helpers::read_and_write::{read_txt_file_to_vec, load_image};

// Image crate
use helpers::image::load_img;
use image::{DynamicImage, ImageResult};

// file_handling crate
use helpers::file_handling::{find_files_by_ext, find_files_by_ext_recursive,
                             list_files, list_files_recursive, file_exists};

// Strings quote
use helpers::strings::{levenshtein, levenshtein_fast, random_string, string_to_trigram,
                       count_unique_words, get_all_words};

fn main() {

    // File handling crate
    // let now = Instant::now();
    // file_handling_crate();
    // println!("Elapsed time file handling : {} ms", now.elapsed().as_millis());


    // Strings crate
    let now = Instant::now();
    strings_crate();
    println!("Elapsed time strings {} ms", now.elapsed().as_millis());
}

fn read_write_create() {
    // Turn a txt file to a vector
    let txt_vec: Vec<String> = read_txt_file_to_vec("path_to_txt_file.txt");

    // load image
    let img: ImageResult<DynamicImage> = load_image("C:/Users/marti/Downloads/images/megaman_single_filled.png");
}

fn images_crate() {
    // load image
    let img: ImageResult<DynamicImage> = load_img("C:/Users/marti/Downloads/images/megaman_single_filled.png");
}

fn file_handling_crate() {
    println!("{:?}", list_files("C:/Users/marti/SynolDriveHome/SynologyDrive/CODE/RUST/TEMPLATE/helpers"));
    println!("{:?}", list_files_recursive("C:/Users/marti/SynolDriveHome/SynologyDrive/CODE/RUST/TEMPLATE/helpers"));
    println!("{:?}", find_files_by_ext("C:/Users/marti/SynolDriveHome/SynologyDrive/CODE/RUST/TEMPLATE/helpers", "rs"));
    println!("{:?}", find_files_by_ext_recursive("C:/Users/marti/SynolDriveHome/SynologyDrive/CODE/RUST/TEMPLATE/helpers", "rs"));
    println!("{:?}", file_exists("path_to_txt_file.txt"));


}


struct StringPair(String, String);

fn strings_crate() {

    /////////////////////////////
    // All Levenshtein distances
    /////////////////////////////

    // let str1 = "Martijn";
    // let str2 = "Martin";
    //
    // println!("{:?}", levenshtein(str1, str2));
    //
    // let mut all_str : Vec<StringPair> = Vec::new();
    // for _ in 0..100{
    //     all_str.push(StringPair(random_string(10), random_string(10)));
    // }
    //
    // let mut total_time_normal : Duration = Duration::new(0, 0);
    // let mut total_time_fast: Duration  = Duration::new(0, 0);
    //
    // let now = Instant::now();
    // for pair in all_str.iter(){
    //     levenshtein(&pair.0, &pair.1);
    // }
    // total_time_normal += now.elapsed();
    //
    // let now = Instant::now();
    // for pair in all_str.iter() {
    //     levenshtein_fast(&pair.0, &pair.1);
    // }
    // total_time_fast += now.elapsed();
    //
    // println!("normal levenshtein time {:?}", total_time_normal);
    // println!("fast levenshtein  time {:?}", total_time_fast);



    println!("{:?}", string_to_trigram("Martijn"));
    println!("{:?}", count_unique_words("Martijn Martijn Martin, ..... !!!!, Martijn"));
    println!("{:?}", get_all_words("Martijn Martijn Martin, ..... !!!!, Martijn"));



}