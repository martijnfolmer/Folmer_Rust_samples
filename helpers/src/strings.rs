use std::cmp::min;
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};

/// Get the first instance of a charactre in a string
pub fn find_first_char_in_string(a: &str, character: char) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    a_chars.iter().position(|&r| r == character).unwrap()
}

/// Get the last instance of a character in a string
pub fn find_last_char_in_string(a: &str, character: char) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    a_chars.iter().position(|&r| r == character).unwrap()
}


/// Get the substring locations for a string
pub fn find_all_substrings_in_string(a: &str, substr: &str) -> Vec<usize>{
    a.match_indices(substr).map(|(i, _)| i).collect()
}


/// Calculate levenshtein distance between 2 strings, using a slow recursive method
pub fn levenshtein(a: &str, b: &str) -> u16 {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    levenshtein_recursive(&a_chars, &b_chars, a_chars.len(), b_chars.len()) as u16
}

/// the recursive function for levenshtein
fn levenshtein_recursive(a: &[char], b: &[char], n: usize, m: usize) -> usize {
    if m == 0 {
        return n;
    }
    if n == 0 {
        return m;
    }

    if a[n - 1] == b[m - 1] {
        return levenshtein_recursive(a, b, n - 1, m - 1);
    }

    1 + min(
        levenshtein_recursive(a, b, n, m - 1),
        min(
            levenshtein_recursive(a, b, n - 1, m),
            levenshtein_recursive(a, b, n - 1, m - 1),
        ),
    )
}

/// A fast version of levenshtein algorithm, getting difference between 2 strings
pub fn levenshtein_fast(a: &str, b: &str) -> usize {
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr = vec![0; b_chars.len() + 1];

    for (i, a_ch) in a.chars().enumerate() {
        curr[0] = i + 1;
        for (j, &b_ch) in b_chars.iter().enumerate() {
            let cost = usize::from(a_ch != b_ch);
            curr[j + 1] = (prev[j + 1] + 1)
                .min(curr[j] + 1)
                .min(prev[j] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }

    prev[b_chars.len()]
}


///Get a random string, with capital letters, lower letters, numbers
pub fn random_string(n: usize) -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut result = String::with_capacity(n);

    for i in 0..n {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_usize(i);
        let idx = (hasher.finish() as usize) % CHARSET.len();
        result.push(CHARSET[idx] as char);
    }

    result
}

/// Trigrams are any combination of letters of three with whitespace next to it
/// e.g. "Martijn" becomes " Ma", "Mar", "art", "rti", "tij", "ijn", "jn "
pub fn string_to_trigram(a: &str) -> Vec<String>{
    let mut all_trigrams: Vec<String> = Vec::new();

    // Empty word, so no trigrams
    if a.len() == 0 {
        return all_trigrams;
    }

    // Add whitespace next to the word
    let word_cur = format!(" {} ", a);
    let chars: Vec<char> = word_cur.chars().collect();

    // Sliding window over it
    for window in chars.windows(3) {
        all_trigrams.push(window.iter().collect());
    }

    all_trigrams
}

/// Given a longer string, count all unique words, without punctuation, and how often it occurs
/// in the text
pub fn count_unique_words(a: &str) -> HashMap<&str, usize> {
    let mut counter: HashMap<&str, usize> = HashMap::new();
    let mut all_words: Vec<&str> = a.split_whitespace().collect();

    for word in all_words.iter_mut() {
        let word_entry = word.trim_matches(|c: char| c.is_ascii_punctuation());
        if word_entry != "" {
            *counter.entry(word_entry).or_insert(0) += 1;
        }
    }

    counter
}


/// Get all words in sequence, without any attached punctuation
/// This will get all punctuation words
pub fn get_all_words(a: &str) -> Vec<&str>{
    let mut all_words: Vec<&str> = a.split_whitespace().collect();

    for word in all_words.iter_mut() {

        let word_check = word.trim_matches(|c: char| c.is_ascii_punctuation());
        if word_check !="" {
            *word = word_check;
        }
    }

    all_words
}
