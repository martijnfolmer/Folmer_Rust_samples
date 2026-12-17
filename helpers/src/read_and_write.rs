use std::fs::{File, write};
use std::io::{self, BufRead, BufReader, BufWriter};
use std::path::Path;
use std::error::Error;

use image::{DynamicImage, ImageResult};

use serde::de::DeserializeOwned;
use serde::Serialize;


// Reading and writing to text files

#[allow(dead_code)]
/// Reads a txt file line-by-line and collects valid lines into a Vec<String>
///
/// Returns an empty Vec if the file cannot be opened.
pub fn read_txt_file_to_vec(path: &str) -> Vec<String> {
    let mut all_lines: Vec<String> = Vec::new();
    if let Ok(lines) = read_lines(path) {
        all_lines = lines.map_while(Result::ok).collect();
    }
    all_lines
}

#[allow(dead_code)]
/// Opens a file and returns an iterator over its buffered lines.
pub fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}


#[allow(dead_code)]
/// Write to the txt file
fn write_text_file<P: AsRef<Path>>(path: P, content: &str) -> io::Result<()> {
    write(path, content)
}



// Json files

#[allow(dead_code)]
/// Read the json file and return it
fn read_json_file<P: AsRef<Path>, T: DeserializeOwned>(path: P) -> Result<T, Box<dyn Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let data = serde_json::from_reader(reader)?;
    Ok(data)
}

#[allow(dead_code)]
fn write_json_file<P: AsRef<Path>, T: Serialize>(path: P, data: &T) -> Result<(), Box<dyn Error>> {
    let file = File::create(path)?;
    let writer = BufWriter::new(file);
    serde_json::to_writer_pretty(writer, data)?;
    Ok(())
}


// Reading image

#[allow(dead_code)]
/// Reads and decodes the image (png, jpeg, etc.) into a dynamicImage
pub fn load_image(path: &str) -> ImageResult<DynamicImage> {
    let img: DynamicImage = image::open(path)?;
    Ok(img) // Check that it contains a valid thing
}

