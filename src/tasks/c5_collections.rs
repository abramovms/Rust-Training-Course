// This chapter is dedicated to some collections: vectors, strings and hash maps

use std::collections::{HashMap, HashSet};

// VECTORS
// ================================================================================================

// ----- 1 --------------------------------------
// Write a function `second_largest(vec: &[i32]) -> Option<i32>` that returns the second largest
// element in the array. If the array has fewer than 2 elements, return `None`.

pub fn second_largest(vec: &[i32]) -> Option<i32> {
    if vec.len() < 2 {
        return None;
    }
    
    let mut sorted = vec.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    
    if sorted.len() < 2 {
        None
    } else {
        Some(sorted[sorted.len() - 2])
    }
}

// ----- 2 --------------------------------------
// Write a function `longest_increasing_subsequence(vec: &[i32]) -> Vec<i32>`` that finds the
// longest strictly increasing subsequence (not necessarily contiguous) in the array.
//
// For the simplicity, assume that there is only one longest increasing subsequence.

pub fn longest_increasing_subsequence(init_sequence: &[i32]) -> Vec<i32> {
    if init_sequence.is_empty() {
        return Vec::new();
    }

    let n = init_sequence.len();
    let mut dp = vec![1; n];
    let mut parrent = vec![None; n];

    for i in 1..n {
        for j in 0..i {
            if init_sequence[i] > init_sequence[j] && dp[i] < dp[j] + 1 {
                dp[i] = dp[j] + 1;
                parrent[i] = Some(j);
            }
        }
    }

    let mut max_length = dp[0];
    let mut max_index = 0;
    for i in 1..n {
        if dp[i] > max_length {
            max_length = dp[i];
            max_index = i;
        }
    }

    let mut res = Vec::new();
    let mut current = Some(max_index);

    while let Some(idx) = current {
        res.push(init_sequence[idx]);
        current = parrent[idx];
    }

    res.reverse();
    res
}

// STRINGS
// ================================================================================================

// ----- 3 --------------------------------------
// Write a function `reverse_words(sentence: &str) -> String` that reverses the order of words in a
// sentence but does not reverse the characters inside each word.

pub fn reverse_words(sentence: &str) -> String {
    sentence
        .split_whitespace()
        .rev()
        .collect::<Vec<&str>>()
        .join(" ")
}

// ----- 4 --------------------------------------
// Write a function `normalize_and_capitalize(sentence: &str) -> String` that:
// - Trims extra spaces at the beginning and end.
// - Converts multiple spaces between words into a single space.
// - Makes the first letter of every word uppercase, and every other letter lowercase, for example
//   "пРеВеД МеДвЕд -> Превед Медвед"

pub fn normalize_and_capitalize(sentence: &str) -> String {
    let words: Vec<&str> = sentence.split_whitespace().collect();
    let mut result = Vec::new();
    
    for word in words {
        let mut capitalized = String::new();
        for (i, ch) in word.chars().enumerate() {
            if i == 0 {
                capitalized.push_str(&ch.to_uppercase().to_string());
            } else {
                capitalized.push_str(&ch.to_lowercase().to_string());
            }
        }
        result.push(capitalized);
    }
    
    result.join(" ")
}

// HASH SET
// ================================================================================================

// ----- 5 --------------------------------------
// Write a function `unique_chars(s: &str) -> bool` that returns true if a string has all unique
// characters (ignoring case), and false otherwise.

pub fn unique_chars(s: &str) -> bool {
    let chars: Vec<_> = s.to_lowercase().chars().collect();
    chars.len() == chars.iter().collect::<HashSet<_>>().len()
}

// HASH MAP
// ================================================================================================

// ----- 6 --------------------------------------
// Write a function `top_k_frequent(nums: Vec<i32>, k: usize) -> Vec<i32>` that returns the `k` most
// frequent numbers in the vector. If `k` is greater than the total number of unique elements in the
// vector, return all of them.

pub fn top_k_frequent(nums: Vec<i32>, k: usize) -> Vec<i32> {
    let mut frequency = HashMap::new();
    for num in nums {
        *frequency.entry(num).or_insert(0) += 1;
    }
    
    let mut vec: Vec<(i32, i32)> = frequency.into_iter().collect();
    vec.sort_by(|a, b| b.1.cmp(&a.1));
    
    vec.into_iter()
        .take(k)
        .map(|(num, _)| num)
        .collect()
}
