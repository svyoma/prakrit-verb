# prakrit-verb

A command-line conjugator for Prakrit verb roots, written in Rust.

- Present, past, future and imperative
- Maharastri, Shauraseni and Magadhi
- Active and passive
- Input in Harvard-Kyoto or Devanagari; output in either or both
- Table, JSON or CSV output; one root or many

It works from grammar rules alone. It contains no dictionary or root list, needs
no network access, and does not check that a root exists.

## Install

You need a Rust toolchain ([rustup.rs](https://rustup.rs)), 1.82 or later.

```bash
git clone https://github.com/svyoma/prakrit-verb.git
cd prakrit-verb
cargo install --path .
```

Or run `cargo build --release` and use `target/release/prakrit-verb`.

## Usage

```console
$ prakrit-verb gam
gam (stem gam) | present, active, maharastri
  third person singular
    gama_i, gamae, game_i
    गमइ, गमए, गमेइ
  third person plural
    gamanti, gamante, gama_ire, gamenti, gaminti, gamente, gaminte, game_ire
    गमन्ति, गमन्ते, गमइरे, गमेन्ति, गमिन्ति, गमेन्ते, गमिन्ते, गमेइरे
  second person singular
    gamasi, gamase, gamesi
    गमसि, गमसे, गमेसि
  second person plural
    gamaha, gama_itthA, gameha, game_itthA
    गमह, गमइत्था, गमेह, गमेइत्था
  first person singular
    gamami, gamAmi, gamemi
    गममि, गमामि, गमेमि
  first person plural
    gamamo, gamAmo, gamemo, gamimo, gamamu, gamAmu, gamemu, gamimu, gamama, gamAma, gamema, gamima
    गममो, गमामो, गमेमो, गमिमो, गममु, गमामु, गमेमु, गमिमु, गमम, गमाम, गमेम, गमिम
```

`_` in Harvard-Kyoto marks two vowels that stay separate: `gama_i` is गमइ,
whereas `gamai` would be गमै.

Choose the tense, dialect, voice and script:

```console
$ prakrit-verb kar -t future -d magadhi -s hk
kar (stem kar) | future, active, magadhi
  third person singular
    karihi_di, karihide, karehi_di, karehide
  third person plural
    karihinti, karihinte, karihi_ire, karehinti, karehinte, karehi_ire
  second person singular
    karihizi, karihize, karehizi, karehize
  second person plural
    karihitthA, karihiha, karehitthA, karehiha
  first person singular
    karihimi, karihAmi, karissaM, karissAmi, karehimi, karehAmi, karessaM, karessAmi
  first person plural
    karihimo, karihimu, karihima, karihAmo, karihAmu, karihAma, karissAmo, karissAmu, karissAma, karihissA, karihitthA, karehimo, karehimu, karehima, karehAmo, karehAmu, karehAma, karessAmo, karessAmu, karessAma, karehissA, karehitthA
```

The past tense has one set of forms for every person and number:

```console
$ prakrit-verb gam -t past --format csv
verb_root,tense,voice,dialect,person,number,forms,devanagari
gam,past,active,maharastri,all,all,gamIa,गमीअ
```

### Roots in i or u

A final `i`/`I` becomes `e`, and `u`/`U` becomes `o`, before the endings are
added. The grammar allows exceptions; `--keep-final-vowel` (`-k`) leaves the
root unchanged.

```console
$ prakrit-verb nI -t past --voice passive
nI (stem ne) | past, passive, maharastri
  all persons and numbers
    neijjasI, neIasI, neijjahI, neIahI, nehijja, nehIa
    नेइज्जसी, नेईअसी, नेइज्जही, नेईअही, नेहिज्ज, नेहीअ

$ prakrit-verb nI -t past -k -s hk
nI (stem nI) | past, active, maharastri
  all persons and numbers
    nIsI, nIhI, nIhIa
```

### Many roots

Roots can be arguments, lines of a file (`-i`), or lines of standard input.
Blank lines and lines starting with `#` are skipped. `batch` and `conjugate` are
accepted as optional subcommand names.

```bash
prakrit-verb gam kar has -t present,future
prakrit-verb -i examples/verbs.txt --all --format csv -o verbs.csv
cat roots.txt | prakrit-verb --all-dialects --json
```

| Option | Values | Default |
|---|---|---|
| `-t`, `--tense` | `present`, `past`, `future`, `imperative` | `present` |
| `-d`, `--dialect` | `maharastri`, `shauraseni`, `magadhi` | `maharastri` |
| `--voice` | `active`, `passive` | `active` |
| `-a`, `--all` | every tense, dialect and voice (`--all-tenses`, `--all-dialects`, `--all-voices` for one axis) | |
| `-f`, `--format` | `table`, `json`, `csv` (`--json` is short for `-f json`) | `table` |
| `-s`, `--script` | `hk`, `devanagari`, `both` | `both` |
| `-i`, `--input` | file of roots | |
| `-o`, `--output` | output file | standard output |
| `-k`, `--keep-final-vowel` | | off |

`-t`, `-d` and `--voice` can be repeated or given a comma-separated list.

JSON output is `{"results": [...], "errors": [...]}`. The exit status is 0 on
success, 1 if any root was rejected (the others are still printed), and 2 for
usage or file errors.

`prakrit-verb interactive` reads roots at a prompt, for example
`bhU future magadhi passive`.

## As a library

```rust
use prakrit_verb::{conjugate, Dialect, Options, Tense, Voice};

let p = conjugate("gam", Tense::Present, Voice::Active, Dialect::Maharastri, Options::default())?;
assert_eq!(p.forms[0].hk, ["gama_i", "gamae", "game_i"]);
```

## Behaviour carried over from the Python original

The rules follow the earlier Python web application exactly, including some
output that a grammarian may want to review:

- Before `nti`, `nte` and `ntu`, a stem ending in a long or `e`/`o` vowel also
  gets a form with `i` or `u` added after it, for example `bhointu` beside
  `bhontu`.
- In the passive past of a vowel-final root, the `hIa` forms come out as
  `...hijja` and `...hIa` without a passive marker before the `h`.

## Changes from 1.x

- Output is deterministic. The random 1-in-20 exception for `i`/`u` roots is now
  the `--keep-final-vowel` flag.
- Devanagari input and output were added. `--encoding hk|slp1` was removed: it
  did not convert anything.
- The binary is named `prakrit-verb`.

`bhUta-kAla/` and `vartamAna-kAla/` hold early single-tense prototypes. They are
not part of the build.

## Development

```bash
cargo test
cargo clippy --all-targets
```

## Licence and attribution

MIT. You are free to use, modify and redistribute this software, including
commercially, provided the copyright and licence notice in [LICENSE](LICENSE) is
kept with it.

To credit it:

> prakrit-verb by Vyom A. Shah, https://github.com/svyoma

The Devanagari and Harvard-Kyoto conventions follow
[Aksharamukha](https://github.com/virtualvinodh/aksharamukha) by Vinodh Rajan.

## References

- Pischel, R. (1900). *Grammatik der Prakrit-Sprachen*
- Woolner, A. C. (1928). *Introduction to Prakrit*
