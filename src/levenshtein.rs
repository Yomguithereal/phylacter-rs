use std::hash::Hash;

use crate::multi_map::LinkedMultiHashMap;

#[derive(Clone, Copy, Hash, Debug, PartialEq)]
enum KeyPosition {
    Leading,
    Trailing,
}

// TODO: get my damlevlte1 back for the final test

// TODO: disallow empty string
fn damerau_levenshtein_lte1_blocks(string: &str) -> [(KeyPosition, String); 4] {
    use KeyPosition::*;

    debug_assert!(!string.is_empty());

    let n = string.chars().count();

    if n == 1 {
        return [
            (Leading, string.to_string()),
            (Trailing, string.to_string()),
            (Leading, "".to_string()),
            (Trailing, "".to_string()),
        ];
    }

    let h = n / 2;

    let mut chars = string.char_indices().skip(h - 1);
    let bhc = chars.next().unwrap().0;
    let hc = chars.next().unwrap().0;
    let ahc = chars.next().unwrap().0;

    if n % 2 == 0 {
        let first_half = &string[..hc];
        let second_half = &string[hc..];

        let mut transposed_first_half = string[..bhc].to_string();
        transposed_first_half.push(string[hc..].chars().next().unwrap());

        let mut transposed_second_half = first_half.chars().last().unwrap().to_string();
        transposed_second_half.push_str(&string[ahc..]);

        [
            (Leading, first_half.to_string()),
            (Trailing, second_half.to_string()),
            (Leading, transposed_first_half),
            (Trailing, transposed_second_half),
        ]
    } else {
        [
            (Leading, string[..hc].to_string()),
            (Trailing, string[hc..].to_string()),
            (Leading, string[..ahc].to_string()),
            (Trailing, string[ahc..].to_string()),
        ]
    }
}

pub struct DamLevLte1Map<V> {
    map: LinkedMultiHashMap<(KeyPosition, String), V>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(string: &str) -> (KeyPosition, String) {
        (KeyPosition::Leading, string.to_string())
    }

    fn t(string: &str) -> (KeyPosition, String) {
        (KeyPosition::Trailing, string.to_string())
    }

    #[test]
    fn test_damerau_levenshtein_1d_blocks() {
        let bonjour_blocks = damerau_levenshtein_lte1_blocks("BONJOUR");

        assert_eq!(bonjour_blocks, [l("BON"), t("JOUR"), l("BONJ"), t("OUR")]);

        let bonjou_blocks = damerau_levenshtein_lte1_blocks("BONJOU");

        assert_eq!(bonjou_blocks, [l("BON"), t("JOU"), l("BOJ"), t("NOU")]);

        let hello_words = [
            "BONJOUR", "BINJOUR", "BONTOUR", "NONJOUR", "ONJOUR", "BONJOU", "BONJOURE", "BONTJOUR",
            "TBONJOUR",
        ];

        let hello_words_transpositions = ["BOJNOUR", "BONOJUR", "OBNJOUR", "BONJORU"];

        let second_transpositions_test = [
            "BONJOU", "OBNJOU", "BNOJOU", "BOJNOU", "BONOJU", "BONJUO", "BONJOUR", "TBONJOU",
            "BONTJOU", "BOTNJOU", "MONJOU",
        ];

        for word in hello_words.iter().chain(&hello_words_transpositions) {
            let blocks = damerau_levenshtein_lte1_blocks(word);

            assert!(
                blocks.iter().any(|b| bonjour_blocks.contains(b)),
                "{} {:?}",
                word,
                blocks
            );
        }

        for word in second_transpositions_test {
            let blocks = damerau_levenshtein_lte1_blocks(word);

            assert!(
                blocks.iter().any(|b| bonjou_blocks.contains(b)),
                "{} {:?}",
                word,
                blocks
            );
        }

        // assert_eq!(
        //     damerau_levenshtein_1d_blocks("h"),
        //     [l("h"), t("h"), l(""), t("")]
        // );
        // assert_eq!(
        //     damerau_levenshtein_1d_blocks("he"),
        //     [l("h"), t("e"), l("e"), t("h")]
        // );
        // assert_eq!(
        //     damerau_levenshtein_1d_blocks("eh"),
        //     [l("e"), t("h"), l("h"), t("e")]
        // );
        // assert_eq!(
        //     damerau_levenshtein_1d_blocks("t"),
        //     [l("t"), t("t"), l(""), t("")]
        // );
        assert_eq!(
            damerau_levenshtein_lte1_blocks("the"),
            [l("t"), t("he"), l("th"), t("e")]
        );
        // assert_eq!(
        //     damerau_levenshtein_1d_blocks("éé"),
        //     [l("é"), t("é"), l("é"), t("é")]
        // );
        assert_eq!(
            damerau_levenshtein_lte1_blocks("ééé"),
            [l("é"), t("éé"), l("éé"), t("é")]
        );
    }
}
