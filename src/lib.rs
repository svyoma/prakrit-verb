//! Prakrit verb conjugation: present, past, future and imperative forms in
//! Maharastri, Shauraseni and Magadhi, active and passive.
//!
//! ```
//! use prakrit_verb::{conjugate, Dialect, Options, Tense, Voice};
//!
//! let p = conjugate("gam", Tense::Present, Voice::Active, Dialect::Maharastri, Options::default())
//!     .unwrap();
//! assert_eq!(p.base_stem, "gam");
//! assert_eq!(p.forms[0].hk[0], "gama_i");
//! assert_eq!(p.forms[0].devanagari[0], "गमइ");
//! ```

mod conjugate;
pub mod translit;

pub use conjugate::{
    conjugate, Dialect, Options, Paradigm, RootError, Slot, Tense, Voice, DIALECTS, TENSES, VOICES,
};
