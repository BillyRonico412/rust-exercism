use std::collections::{HashMap, HashSet};

pub fn anagrams_for<'a>(word: &str, possible_anagrams: &'a [&str]) -> HashSet<&'a str> {
    let word = word.to_lowercase();
    let chars_map = get_chars_map(&word);
    possible_anagrams
        .iter()
        .filter_map(|&candidate| {
            let candidate_lower = candidate.to_lowercase();
            (candidate_lower != word && get_chars_map(&candidate_lower) == chars_map)
                .then_some(candidate)
        })
        .collect()
}

fn get_chars_map(w: &str) -> HashMap<char, u32> {
    let mut chars_map = HashMap::new();
    w.chars().for_each(|c| {
        *(chars_map.entry(c.to_ascii_lowercase()).or_default()) += 1;
    });
    chars_map
}
