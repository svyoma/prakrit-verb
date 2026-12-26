use crate::translit::{devanagari_to_hk, hk_to_devanagari, is_devanagari};
use serde::Serialize;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tense {
    Present,
    Past,
    Future,
    Imperative,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Voice {
    Active,
    Passive,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Dialect {
    Maharastri,
    Shauraseni,
    Magadhi,
}

pub const TENSES: [Tense; 4] = [
    Tense::Present,
    Tense::Past,
    Tense::Future,
    Tense::Imperative,
];
pub const VOICES: [Voice; 2] = [Voice::Active, Voice::Passive];
pub const DIALECTS: [Dialect; 3] = [Dialect::Maharastri, Dialect::Shauraseni, Dialect::Magadhi];

impl Tense {
    pub fn as_str(self) -> &'static str {
        match self {
            Tense::Present => "present",
            Tense::Past => "past",
            Tense::Future => "future",
            Tense::Imperative => "imperative",
        }
    }
}

impl Voice {
    pub fn as_str(self) -> &'static str {
        match self {
            Voice::Active => "active",
            Voice::Passive => "passive",
        }
    }
}

impl Dialect {
    pub fn as_str(self) -> &'static str {
        match self {
            Dialect::Maharastri => "maharastri",
            Dialect::Shauraseni => "shauraseni",
            Dialect::Magadhi => "magadhi",
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Options {
    /// Take the exception to the rule i/I > e and u/U > o: leave the final
    /// vowel of the root as it is.
    pub keep_final_vowel: bool,
}

/// The forms for one person and number. The past tense has a single slot with
/// person and number both `all`.
#[derive(Debug, Clone, Serialize)]
pub struct Slot {
    pub person: &'static str,
    pub number: &'static str,
    pub hk: Vec<String>,
    pub devanagari: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Paradigm {
    /// The root as given.
    pub root: String,
    /// The root the forms are built on, in Harvard-Kyoto.
    pub base_stem: String,
    pub vowel_ending: bool,
    pub tense: Tense,
    pub voice: Voice,
    pub dialect: Dialect,
    pub forms: Vec<Slot>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootError {
    Empty,
    BadCharacter(char),
}

impl fmt::Display for RootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RootError::Empty => write!(f, "empty verb root"),
            RootError::BadCharacter(c) => write!(
                f,
                "unsupported character {c:?} (use Harvard-Kyoto or Devanagari)"
            ),
        }
    }
}

impl std::error::Error for RootError {}

/// Endings per slot, in the order third sg/pl, second sg/pl, first sg/pl.
type Affixes = [&'static [&'static str]; 6];

const SLOTS: [(&str, &str); 6] = [
    ("third", "singular"),
    ("third", "plural"),
    ("second", "singular"),
    ("second", "plural"),
    ("first", "singular"),
    ("first", "plural"),
];

fn present_affixes(dialect: Dialect) -> Affixes {
    let (third_sg, second_sg): (&[_], &[_]) = match dialect {
        Dialect::Maharastri => (&["_i", "e"], &["si", "se"]),
        Dialect::Shauraseni => (&["di", "de"], &["si", "se"]),
        Dialect::Magadhi => (&["di", "de"], &["zi", "ze"]),
    };
    [
        third_sg,
        &["nti", "nte", "_ire"],
        second_sg,
        &["ha", "_itthA"],
        &["mi"],
        &["mo", "mu", "ma"],
    ]
}

fn imperative_affixes(dialect: Dialect) -> Affixes {
    let (third_sg, second_sg): (&[_], &[_]) = match dialect {
        Dialect::Maharastri => (&["_u"], &["hi", "su"]),
        Dialect::Shauraseni => (&["du"], &["hi", "su"]),
        Dialect::Magadhi => (&["du"], &["hi", "zu"]),
    };
    [third_sg, &["ntu"], second_sg, &["ha"], &["mo"], &["mu"]]
}

fn future_affixes(dialect: Dialect) -> Affixes {
    let (third_sg, second_sg): (&[_], &[_]) = match dialect {
        Dialect::Maharastri => (&["hi_i", "hie"], &["hisi", "hise"]),
        Dialect::Shauraseni => (&["hi_di", "hide"], &["hisi", "hise"]),
        Dialect::Magadhi => (&["hi_di", "hide"], &["hizi", "hize"]),
    };
    [
        third_sg,
        &["hinti", "hinte", "hi_ire"],
        second_sg,
        &["hitthA", "hiha"],
        &["himi", "hAmi", "ssaM", "ssAmi"],
        &[
            "himo", "himu", "hima", "hAmo", "hAmu", "hAma", "ssAmo", "ssAmu", "ssAma", "hissA",
            "hitthA",
        ],
    ]
}

fn is_vowel(c: char) -> bool {
    "aeiouAEIOU".contains(c)
}

fn ends_in_vowel(s: &str) -> bool {
    s.chars().next_back().is_some_and(is_vowel)
}

fn normalize(root: &str) -> Result<String, RootError> {
    let root = root.trim();
    let hk = if is_devanagari(root) {
        devanagari_to_hk(root).map_err(RootError::BadCharacter)?
    } else {
        root.to_string()
    };
    if let Some(c) = hk
        .chars()
        .find(|&c| !"aAiIuUReoMHkgGcjJTDNtdnpbmyrlLvzSsh_~".contains(c))
    {
        return Err(RootError::BadCharacter(c));
    }
    if !hk.chars().any(|c| c.is_ascii_alphabetic()) {
        return Err(RootError::Empty);
    }
    Ok(hk)
}

/// i/I > e and u/U > o at the end of a root.
fn change_final_vowel(root: &mut String) {
    let new = match root.chars().next_back() {
        Some('i' | 'I') => 'e',
        Some('u' | 'U') => 'o',
        _ => return,
    };
    root.pop();
    root.push(new);
}

fn push_unique(forms: &mut Vec<String>, form: String) {
    if !forms.contains(&form) {
        forms.push(form);
    }
}

/// Stem variants with the passive infixes `ijja` and `Ia`, replacing a final
/// vowel found in `drop`.
fn passive(stems: Vec<String>, drop: &[char]) -> Vec<String> {
    stems
        .iter()
        .flat_map(|stem| {
            let base = stem.strip_suffix(drop).unwrap_or(stem);
            [format!("{base}ijja"), format!("{base}Ia")]
        })
        .collect()
}

/// Present indicative and imperative.
fn present(root: &str, voice: Voice, imperative: bool, dialect: Dialect) -> Vec<Vec<String>> {
    // A vowel-final root takes an optional `a`; a consonant-final one must.
    let mut stems = if ends_in_vowel(root) {
        vec![root.to_string(), format!("{root}a")]
    } else {
        vec![format!("{root}a")]
    };
    if voice == Voice::Passive {
        stems = passive(stems, &['a']);
    }
    // Every stem in `a` also appears with `e`.
    let stems: Vec<String> = stems
        .into_iter()
        .flat_map(|stem| {
            let e = stem.strip_suffix('a').map(|b| format!("{b}e"));
            std::iter::once(stem).chain(e)
        })
        .collect();

    let affixes = if imperative {
        imperative_affixes(dialect)
    } else {
        present_affixes(dialect)
    };

    affixes
        .iter()
        .map(|endings| {
            let mut forms = Vec::new();
            for stem in &stems {
                let base = stem.strip_suffix(['a', 'e']).unwrap_or(stem);
                for &affix in *endings {
                    let indicative = !imperative;
                    // `e` and `se` attach only to stems in `a`.
                    if indicative && (affix == "e" || affix == "se") && !stem.ends_with('a') {
                        continue;
                    }
                    if indicative && affix == "mi" && stem.ends_with('a') {
                        for v in ["a", "A", "e"] {
                            push_unique(&mut forms, format!("{base}{v}{affix}"));
                        }
                        continue;
                    }
                    if indicative && matches!(affix, "mo" | "mu" | "ma") && stem.ends_with('a') {
                        for v in ["a", "A", "e", "i"] {
                            push_unique(&mut forms, format!("{base}{v}{affix}"));
                        }
                        continue;
                    }
                    push_unique(&mut forms, format!("{stem}{affix}"));
                    // Optional shortening before a conjunct consonant.
                    if matches!(affix, "nti" | "nte" | "ntu") {
                        let short = match stem.chars().next_back() {
                            Some('I' | 'e') => Some('i'),
                            Some('U' | 'o') => Some('u'),
                            _ => None,
                        };
                        if let Some(v) = short {
                            push_unique(&mut forms, format!("{base}{v}{affix}"));
                        }
                    }
                }
            }
            forms
        })
        .collect()
}

fn future(root: &str, voice: Voice, dialect: Dialect) -> Vec<Vec<String>> {
    let vowel_final = ends_in_vowel(root);
    let mut stems = if vowel_final {
        vec![root.to_string(), format!("{root}a")]
    } else {
        vec![format!("{root}i"), format!("{root}e")]
    };
    if voice == Voice::Passive {
        stems = passive(stems, &['a', 'i', 'e']);
    }
    future_affixes(dialect)
        .iter()
        .map(|endings| {
            let mut forms = Vec::new();
            for stem in &stems {
                for &affix in *endings {
                    match stem.strip_suffix(|_: char| true) {
                        // The added `a` of a vowel-final root becomes `i` or `e`.
                        Some(base) if vowel_final && voice == Voice::Active && stem != root => {
                            push_unique(&mut forms, format!("{base}i{affix}"));
                            push_unique(&mut forms, format!("{base}e{affix}"));
                        }
                        _ => push_unique(&mut forms, format!("{stem}{affix}")),
                    }
                }
            }
            forms
        })
        .collect()
}

/// One set of forms for every person and number.
fn past(root: &str, voice: Voice) -> Vec<String> {
    // 8.3.162 (vowel-final) and 8.3.163 (consonant-final).
    let forms: Vec<String> = if ends_in_vowel(root) {
        ["sI", "hI", "hIa"]
            .iter()
            .map(|s| format!("{root}{s}"))
            .collect()
    } else {
        vec![format!("{root}Ia")]
    };
    if voice == Voice::Active {
        return forms;
    }
    let mut out = Vec::new();
    for form in &forms {
        // Order matters: a form in `hIa` is matched by the `Ia` rule.
        let (base, tail) = if let Some(base) = form.strip_suffix("Ia") {
            (base, "")
        } else if let Some(base) = form.strip_suffix("sI") {
            (base, "sI")
        } else if let Some(base) = form.strip_suffix("hI") {
            (base, "hI")
        } else {
            (form.as_str(), "")
        };
        out.push(format!("{base}ijja{tail}"));
        out.push(format!("{base}Ia{tail}"));
    }
    out
}

fn slot(person: &'static str, number: &'static str, hk: Vec<String>) -> Slot {
    let devanagari = hk.iter().map(|f| hk_to_devanagari(f)).collect();
    Slot {
        person,
        number,
        hk,
        devanagari,
    }
}

/// Conjugate a root given in Harvard-Kyoto or Devanagari.
pub fn conjugate(
    root: &str,
    tense: Tense,
    voice: Voice,
    dialect: Dialect,
    options: Options,
) -> Result<Paradigm, RootError> {
    let mut stem = normalize(root)?;
    if !options.keep_final_vowel {
        change_final_vowel(&mut stem);
    }

    let rows = match tense {
        Tense::Present => present(&stem, voice, false, dialect),
        Tense::Imperative => present(&stem, voice, true, dialect),
        Tense::Future => future(&stem, voice, dialect),
        Tense::Past => vec![past(&stem, voice)],
    };
    let forms = if tense == Tense::Past {
        rows.into_iter().map(|f| slot("all", "all", f)).collect()
    } else {
        SLOTS
            .iter()
            .zip(rows)
            .map(|(&(p, n), f)| slot(p, n, f))
            .collect()
    };

    Ok(Paradigm {
        root: root.trim().to_string(),
        vowel_ending: ends_in_vowel(&stem),
        base_stem: stem,
        tense,
        voice,
        dialect,
        forms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(root: &str, tense: Tense, voice: Voice) -> Paradigm {
        conjugate(root, tense, voice, Dialect::Maharastri, Options::default()).unwrap()
    }

    #[test]
    fn present_consonant_root() {
        let p = run("gam", Tense::Present, Voice::Active);
        assert_eq!(p.forms[0].hk, ["gama_i", "gamae", "game_i"]);
        assert_eq!(p.forms[4].hk, ["gamami", "gamAmi", "gamemi"]);
        assert_eq!(p.forms[5].hk.len(), 12);
    }

    #[test]
    fn imperative_shortens_before_ntu() {
        let p = run("ne", Tense::Imperative, Voice::Active);
        assert!(p.forms[1].hk.contains(&"nentu".to_string()));
        assert!(p.forms[1].hk.contains(&"nintu".to_string()));
    }

    #[test]
    fn future_stems() {
        let p = run("kar", Tense::Future, Voice::Active);
        assert_eq!(
            p.forms[0].hk,
            ["karihi_i", "karihie", "karehi_i", "karehie"]
        );
    }

    #[test]
    fn past_has_one_slot() {
        let p = run("gam", Tense::Past, Voice::Active);
        assert_eq!(p.forms.len(), 1);
        assert_eq!(p.forms[0].hk, ["gamIa"]);
        let p = run("gam", Tense::Past, Voice::Passive);
        assert_eq!(p.forms[0].hk, ["gamijja", "gamIa"]);
    }

    #[test]
    fn final_vowel_change_and_exception() {
        assert_eq!(run("nI", Tense::Past, Voice::Active).base_stem, "ne");
        let keep = Options {
            keep_final_vowel: true,
        };
        let p = conjugate("nI", Tense::Past, Voice::Active, Dialect::Maharastri, keep).unwrap();
        assert_eq!(p.base_stem, "nI");
        assert_eq!(p.forms[0].hk, ["nIsI", "nIhI", "nIhIa"]);
    }

    #[test]
    fn devanagari_input_and_bad_input() {
        assert_eq!(run("गम्", Tense::Past, Voice::Active).base_stem, "gam");
        let err = |r| {
            conjugate(
                r,
                Tense::Past,
                Voice::Active,
                Dialect::Magadhi,
                Options::default(),
            )
            .unwrap_err()
        };
        assert_eq!(err("  "), RootError::Empty);
        assert_eq!(err("ga m"), RootError::BadCharacter(' '));
        assert_eq!(err("gam1"), RootError::BadCharacter('1'));
    }
}
