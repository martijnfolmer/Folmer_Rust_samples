#![allow(dead_code)] // Usefull for not getting warnings for not using certain helper functions

/// Advent of code functions
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

/// Reads a file line-by-line and collects valid lines into a Vec<String>.
///
/// Returns an empty Vec if the file cannot be opened.
pub fn input_file_to_vec(path: &str) -> Vec<String> {
    let mut all_lines: Vec<String> = Vec::new();
    if let Ok(lines) = read_lines(path) {
        all_lines = lines.map_while(Result::ok).collect();
    }
    all_lines
}

/// Parses a slice of strings into a Vec<i32>, skipping any lines that fail to parse.
pub fn vec_string_to_vec_int32(lines: &[String]) -> Vec<i32> {
    lines
        .iter()
        .filter_map(|line| line.trim().parse::<i32>().ok())
        .collect()
}

/// Counts the occurrences of each integer in numbers and returns a HashMap<number, count>.
pub fn turn_vec_to_hashmap_count(numbers: &[i32]) -> HashMap<i32, i32> {
    let mut dict: HashMap<i32, i32> = HashMap::new();
    for &num in numbers {
        *dict.entry(num).or_insert(0) += 1;
    }
    dict
}

/// Sorts a slice in descending order and returns the top n unique values.
pub fn get_top_n_unique(vec: &[i32], n: usize) -> Vec<i32> {
    let mut sorted = vec.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    sorted.dedup();
    sorted.into_iter().take(n).collect()
}

/// Sorts a slice in descending order and returns the top n elements (duplicates included).
pub fn get_top_n(vec: &[i32], n: usize) -> Vec<i32> {
    let mut sorted = vec.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    sorted.into_iter().take(n).collect()
}

/// Returns the top n (key, count) pairs from dict sorted by count descending.
///
/// Ties in count are broken deterministically by larger key first.
pub fn get_top_n_frequent(dict: &HashMap<i32, i32>, n: usize) -> Vec<(i32, i32)> {
    let mut entries: Vec<(i32, i32)> = dict.iter().map(|(&k, &v)| (k, v)).collect();
    entries.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    entries.into_iter().take(n).collect()
}

/// Returns the bottom n (key, count) pairs from dict sorted by count ascending.
///
/// Ties in count are broken deterministically by smaller key first.
pub fn get_bottom_n_frequent(dict: &HashMap<i32, i32>, n: usize) -> Vec<(i32, i32)> {
    let mut entries: Vec<(i32, i32)> = dict.iter().map(|(&k, &v)| (k, v)).collect();
    entries.sort_unstable_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    entries.into_iter().take(n).collect()
}

/// Returns the (key, value) pair with the highest value in dict, or None if empty.
pub fn max_key_val(dict: &HashMap<i32, i32>) -> Option<(i32, i32)> {
    dict.iter()
        .max_by_key(|entry| entry.1)
        .map(|(&k, &v)| (k, v))
}

/// Opens a file and returns an iterator over its buffered lines.
pub fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

/// Fins all the coordinates of a specific char inside of the input of the puzzle (so a grid)
pub fn get_coordinates_of_char(input: &[String], char_to_find: char) -> Vec<(isize, isize)> {
    let mut all_locs: Vec<(isize, isize)> = Vec::new();
    for (row, line) in input.iter().enumerate() {
        let locs = line.char_indices().filter_map(|(col, c)| {
            if c == char_to_find {
                // Store consistently as (x, y) -> (col, row)
                Some((col as isize, row as isize))
            } else {
                None
            }
        });
        all_locs.extend(locs);
    }
    all_locs
}

/// Get all the indexes of a certain char inside a line
pub fn get_indices_of_char(line: &str, char_to_find: char) -> Vec<usize> {
    line.char_indices()
        .filter_map(|(idx, c)| (c == char_to_find).then_some(idx))
        .collect()
}

/// find if a string has a repeating pattern, either return none or the pattern
pub fn find_repeating_pattern(s: &str) -> Option<&str> {
    if s.is_empty() {
        return None;
    }

    let chars: Vec<(usize, char)> = s.char_indices().collect();
    let n = chars.len();

    // Check shorter patterns first (1 up to half the string)
    for len in 1..=(n / 2) {
        let pattern_byte_end = chars[len].0;
        let pattern = &s[..pattern_byte_end];

        let is_repeating = chars
            .iter()
            .zip(pattern.chars().cycle())
            .all(|(&(_, c), p)| c == p);

        if is_repeating {
            return Some(pattern);
        }
    }

    // No shorter period exists, so the entire string is 1 full repeat
    Some(s)
}

/// Split by character
pub fn split_by_char(input: &str, delimiter: char) -> Vec<&str> {
    input.split(delimiter).collect()
}

/// Generate all permutations of a fixed length r without repeating elements.
///
/// Each element from items can appear at most once in a given permutation.
/// Order matters, so [1, 2] and [2, 1] are treated as distinct.
///
/// Returns vec![vec![]] if r is 0, or an empty Vec if r exceeds items.len().
pub fn permutations_without_replacement_fixed_length<T: Clone>(items: &[T], r: usize) -> Vec<Vec<T>> {
    if r == 0 {
        return vec![vec![]];
    }

    let mut permutations = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let mut remaining = Vec::with_capacity(items.len() - 1);
        remaining.extend_from_slice(&items[..i]);
        remaining.extend_from_slice(&items[i + 1..]);

        for mut perm in permutations_without_replacement_fixed_length(&remaining, r - 1) {
            let mut next = Vec::with_capacity(perm.len() + 1);
            next.push(item.clone());
            next.append(&mut perm);
            permutations.push(next);
        }
    }
    permutations
}

/// Generate all permutations of length 0 up to r without repeating elements.
///
/// Each element from items can appear at most once in a given permutation.
/// Includes the empty permutation vec![] as well as all shorter permutations
/// up to length r.
pub fn permutations_without_replacement_non_fixed_length<T: Clone>(items: &[T], r: usize) -> Vec<Vec<T>> {
    if r == 0 {
        return vec![vec![]];
    }

    let mut permutations = vec![vec![]];
    for (i, item) in items.iter().enumerate() {
        let mut remaining = Vec::with_capacity(items.len() - 1);
        remaining.extend_from_slice(&items[..i]);
        remaining.extend_from_slice(&items[i + 1..]);

        for mut perm in permutations_without_replacement_non_fixed_length(&remaining, r - 1) {
            let mut next = Vec::with_capacity(perm.len() + 1);
            next.push(item.clone());
            next.append(&mut perm);
            permutations.push(next);
        }
    }
    permutations
}

/// Generate all permutations of a fixed length r with repeating elements allowed.
///
/// Each element from items can be chosen multiple times in the same permutation.
/// Returns vec![vec![]] if r is 0.
pub fn permutations_with_replacement_fixed_length<T: Clone>(items: &[T], r: usize) -> Vec<Vec<T>> {
    if r == 0 {
        return vec![vec![]];
    }

    let mut permutations = Vec::new();
    for item in items {
        for mut perm in permutations_with_replacement_fixed_length(items, r - 1) {
            let mut next = Vec::with_capacity(perm.len() + 1);
            next.push(item.clone());
            next.append(&mut perm);
            permutations.push(next);
        }
    }
    permutations
}

/// Generate all permutations of length 0 up to r with repeating elements allowed.
///
/// Each element from items can be chosen multiple times in the same permutation.
/// Includes all permutations of size 0, 1, ..., r ordered from shortest to longest
/// without producing duplicate shorter permutations.
pub fn permutations_with_replacement_non_fixed_length<T: Clone>(items: &[T], r: usize) -> Vec<Vec<T>> {
    if r == 0 {
        return vec![vec![]];
    }

    let shorter_perms = permutations_with_replacement_non_fixed_length(items, r - 1);
    let mut permutations = shorter_perms.clone();

    for perm in &shorter_perms {
        if perm.len() == r - 1 {
            for item in items {
                let mut next = Vec::with_capacity(perm.len() + 1);
                next.push(item.clone());
                next.extend_from_slice(perm);
                permutations.push(next);
            }
        }
    }

    permutations
}
