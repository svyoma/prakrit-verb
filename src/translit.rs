//! The small part of Devanagari <-> Harvard-Kyoto transliteration the
//! conjugator needs. It follows Aksharamukha's conventions, including `_` to
//! mark a hiatus (`gama_i` is गमइ, `gamai` is गमै).

const CONSONANTS: &[(char, &str)] = &[
    ('क', "k"),
    ('ख', "kh"),
    ('ग', "g"),
    ('घ', "gh"),
    ('ङ', "G"),
    ('च', "c"),
    ('छ', "ch"),
    ('ज', "j"),
    ('झ', "jh"),
    ('ञ', "J"),
    ('ट', "T"),
    ('ठ', "Th"),
    ('ड', "D"),
    ('ढ', "Dh"),
    ('ण', "N"),
    ('त', "t"),
    ('थ', "th"),
    ('द', "d"),
    ('ध', "dh"),
    ('न', "n"),
    ('प', "p"),
    ('फ', "ph"),
    ('ब', "b"),
    ('भ', "bh"),
    ('म', "m"),
    ('य', "y"),
    ('र', "r"),
    ('ल', "l"),
    ('व', "v"),
    ('श', "z"),
    ('ष', "S"),
    ('स', "s"),
    ('ह', "h"),
    ('ळ', "L"),
];

/// (independent vowel, dependent sign, HK). `a` has no sign.
const VOWELS: &[(char, Option<char>, &str)] = &[
    ('अ', None, "a"),
    ('आ', Some('ा'), "A"),
    ('इ', Some('ि'), "i"),
    ('ई', Some('ी'), "I"),
    ('उ', Some('ु'), "u"),
    ('ऊ', Some('ू'), "U"),
    ('ऋ', Some('ृ'), "R"),
    ('ॠ', Some('ॄ'), "RR"),
    ('ऌ', Some('ॢ'), "lR"),
    ('ॡ', Some('ॣ'), "lRR"),
    ('ए', Some('े'), "e"),
    ('ऐ', Some('ै'), "ai"),
    ('ओ', Some('ो'), "o"),
    ('औ', Some('ौ'), "au"),
];

const MARKS: &[(char, &str)] = &[('ं', "M"), ('ः', "H"), ('ँ', "~")];

const VIRAMA: char = '्';

/// True if the text holds any character from the Devanagari block.
pub fn is_devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c))
}

fn longest<'a, T>(table: &'a [T], key: impl Fn(&T) -> &str, s: &str) -> Option<&'a T> {
    table
        .iter()
        .filter(|row| s.starts_with(key(row)))
        .max_by_key(|row| key(row).len())
}

/// Harvard-Kyoto to Devanagari. Characters outside the scheme pass through.
pub fn hk_to_devanagari(hk: &str) -> String {
    let mut out = String::with_capacity(hk.len() * 3);
    // True while the last consonant written still awaits its vowel.
    let mut open = false;
    // True if the last thing read was a consonant.
    let mut after_consonant = false;
    let mut rest = hk;

    while let Some(first) = rest.chars().next() {
        let consonant = longest(CONSONANTS, |r| r.1, rest);
        let vowel = longest(VOWELS, |r| r.2, rest);
        // `lR` is the vowel ऌ, not ल followed by ऋ.
        let consonant = consonant.filter(|c| vowel.is_none_or(|v| v.2.len() <= c.1.len()));

        if let Some(&(deva, roman)) = consonant {
            if open {
                out.push(VIRAMA);
            }
            out.push(deva);
            open = true;
            after_consonant = true;
            rest = &rest[roman.len()..];
            continue;
        }
        if let Some(&(independent, sign, roman)) = vowel {
            if open {
                out.extend(sign);
            } else {
                out.push(independent);
            }
            open = false;
            after_consonant = false;
            rest = &rest[roman.len()..];
            continue;
        }

        if open {
            out.push(VIRAMA);
            open = false;
        }
        rest = &rest[first.len_utf8()..];
        if first == '_' {
            // A separator is silent after a consonant and before i or u.
            let silent = after_consonant || rest.starts_with('i') || rest.starts_with('u');
            if !silent {
                out.push('_');
            }
        } else if let Some(&(mark, _)) = MARKS.iter().find(|m| m.1.starts_with(first)) {
            out.push(mark);
        } else {
            out.push(first);
        }
        after_consonant = false;
    }
    if open {
        out.push(VIRAMA);
    }
    out
}

/// Devanagari to Harvard-Kyoto. Returns the first unsupported character as the
/// error.
pub fn devanagari_to_hk(deva: &str) -> Result<String, char> {
    let mut out = String::with_capacity(deva.len());
    // True while the last consonant still carries its inherent `a`.
    let mut inherent = false;
    // True if a vowel sign or virama may follow.
    let mut after_consonant = false;

    for c in deva.chars() {
        if c == '\u{200C}' || c == '\u{200D}' {
            continue;
        }
        if let Some(&(_, _, roman)) = VOWELS.iter().find(|v| v.1 == Some(c)) {
            if !after_consonant {
                return Err(c);
            }
            out.push_str(roman);
            inherent = false;
            after_consonant = false;
            continue;
        }
        if c == VIRAMA {
            if !after_consonant {
                return Err(c);
            }
            inherent = false;
            after_consonant = false;
            continue;
        }
        if inherent {
            out.push('a');
            inherent = false;
        }
        after_consonant = false;
        if let Some(&(_, roman)) = CONSONANTS.iter().find(|r| r.0 == c) {
            out.push_str(roman);
            inherent = true;
            after_consonant = true;
        } else if let Some(&(_, _, roman)) = VOWELS.iter().find(|v| v.0 == c) {
            if (roman == "i" || roman == "u") && out.ends_with('a') {
                out.push('_');
            }
            out.push_str(roman);
        } else if let Some(&(_, roman)) = MARKS.iter().find(|m| m.0 == c) {
            out.push_str(roman);
        } else if c.is_ascii() {
            out.push(c);
        } else {
            return Err(c);
        }
    }
    if inherent {
        out.push('a');
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_devanagari() {
        assert_eq!(hk_to_devanagari("gam"), "गम्");
        assert_eq!(hk_to_devanagari("gama_i"), "गमइ");
        assert_eq!(hk_to_devanagari("gamai"), "गमै");
        assert_eq!(hk_to_devanagari("gama_itthA"), "गमइत्था");
        assert_eq!(hk_to_devanagari("hA_ire"), "हाइरे");
        assert_eq!(hk_to_devanagari("kIa"), "कीअ");
        assert_eq!(hk_to_devanagari("a_e"), "अ_ए");
    }

    #[test]
    fn to_hk() {
        assert_eq!(devanagari_to_hk("गम्").unwrap(), "gam");
        assert_eq!(devanagari_to_hk("गम").unwrap(), "gama");
        assert_eq!(devanagari_to_hk("गमइ").unwrap(), "gama_i");
        assert_eq!(devanagari_to_hk("भू").unwrap(), "bhU");
        assert_eq!(devanagari_to_hk("ज्ञा").unwrap(), "jJA");
        assert!(devanagari_to_hk("ाक").is_err());
    }
}
