// We can declare each crate in the lib.rs, so we can include it in the toml file of other projects

pub mod read_and_write;
pub mod image;
pub mod file_handling;
pub mod strings;
pub mod aoc;
pub mod pathfinding;
pub mod algorithms;
pub mod git;
// pub use read_and_write::*



pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}


pub fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome from the helper crate.", name)
}

pub fn add_numbers(a: i32, b: i32) -> i32 {
    a + b
}