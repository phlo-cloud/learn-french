//! Sound pairs: Polish sounds an English ear runs together — sz and ś, cz
//! and ć, ż and sz, ą and o, ę and e, y and i, ł and l — heard in pairs of
//! real words that differ only there ("proszę" / "prosię"). The app says
//! one; the learner picks which it was; then the other is played, so the
//! two are heard side by side.
//!
//! Pairs come from two places:
//! - a word's own near neighbour, which the tutor gives when it makes the
//!   word (`words.near_pl`, `near_en`: schema 10);
//! - the built-in list below, the core contrasts, which ships with the app
//!   like the demo course. Its pairs have ids derived from their words
//!   (DATA.md), the same on every device; nothing is written for them.
//!
//! A words lesson ends with a short round of them, and a sentences lesson
//! has one before its gaps, but only of pairs with the lesson's own words
//! (see [`for_words`], [`for_sentences`]): a pair that merely shares a sound
//! with them is not played. The quick game "Sound pairs" plays the whole
//! built-in list.

use std::collections::HashSet;

use rand::seq::SliceRandom;
use serde::Serialize;

use crate::models::{Exercise, Pair};
use crate::session::{split_punctuation, SentenceRow, WordRow};
#[allow(unused_imports)]
use crate::ids::*;

/// Sound pairs in a lesson's round: a short one.
// Spec: SPK-9, SPK-11
pub const ROUND: usize = 2;

/// One contrast: what to listen for, the letters that make it, and real word
/// pairs that differ only there.
struct Contrast {
    /// What the card says to listen for.
    label: &'static str,
    /// A word with any of these has the sound.
    letters: &'static [&'static str],
    /// (Polish, English) and (Polish, English): the pair.
    pairs: &'static [(&'static str, &'static str, &'static str, &'static str)],
}

const CONTRASTS: &[Contrast] = &[
    Contrast {
        label: "u or ou",
        letters: &["ou"],
        pairs: &[("rue", "street", "roue", "wheel"), ("dessus", "above", "dessous", "below"), ("tu", "you", "tout", "all")],
    },
    Contrast {
        label: "é or è",
        letters: &["é", "è"],
        pairs: &[("pré", "meadow", "près", "near"), ("fée", "fairy", "fait", "fact")],
    },
    Contrast {
        label: "an or on",
        letters: &["an", "en", "on"],
        pairs: &[("sans", "without", "son", "sound"), ("vent", "wind", "vont", "they go"), ("temps", "time", "ton", "tone")],
    },
    Contrast {
        label: "in or an",
        letters: &["in", "ain", "an", "en"],
        pairs: &[("vin", "wine", "vent", "wind"), ("bain", "bath", "banc", "bench")],
    },
    Contrast {
        label: "in or on",
        letters: &["in", "ain", "on"],
        pairs: &[("pain", "bread", "pont", "bridge"), ("bain", "bath", "bon", "good")],
    },
    Contrast {
        label: "s or z",
        letters: &["ss", "s"],
        pairs: &[("poisson", "fish", "poison", "poison"), ("dessert", "dessert", "désert", "desert"), ("coussin", "cushion", "cousin", "cousin")],
    },
    Contrast {
        label: "ch or j",
        letters: &["ch", "j"],
        pairs: &[("chou", "cabbage", "joue", "cheek"), ("chez", "at", "jet", "throw")],
    },
    Contrast {
        label: "eu or ou",
        letters: &["eu", "ou"],
        pairs: &[("deux", "two", "doux", "soft"), ("peu", "little", "pou", "louse")],
    },
    Contrast {
        label: "b or v",
        letters: &["b", "v"],
        pairs: &[("boire", "to drink", "voir", "to see"), ("bain", "bath", "vin", "wine")],
    },
    Contrast {
        label: "p or b",
        letters: &["p", "b"],
        pairs: &[("pain", "bread", "bain", "bath"), ("pas", "step", "bas", "low")],
    },
];

/// A pair of words to tell apart by ear.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SoundPair {
    /// A built-in pair's derived id; None for a word's own neighbour.
    pub id: Option<SoundPairId>,
    /// What to listen for: "sz or ś".
    pub label: String,
    pub a: String,
    pub a_en: String,
    pub b: String,
    pub b_en: String,
}

/// A built-in pair's id: from its words, so it is the same everywhere.
fn pair_id(a: &str, b: &str) -> SoundPairId {
    SoundPairId::derived("sound-pair", &format!("{a}/{b}"))
}

/// The built-in pairs, every one.
pub fn built_in() -> Vec<SoundPair> {
    CONTRASTS
        .iter()
        .flat_map(|c| {
            c.pairs.iter().map(|(a, a_en, b, b_en)| SoundPair {
                id: Some(pair_id(a, b)),
                label: c.label.into(),
                a: (*a).into(),
                a_en: (*a_en).into(),
                b: (*b).into(),
                b_en: (*b_en).into(),
            })
        })
        .collect()
}

/// What to listen for between two words: the first contrast whose letters
/// one word has and the other hasn't.
pub fn label_for(a: &str, b: &str) -> String {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    CONTRASTS
        .iter()
        .find(|c| c.letters.iter().any(|l| a.contains(l) != b.contains(l)))
        .map_or_else(|| "Listen closely".into(), |c| c.label.into())
}

/// A word as pairs are matched on: lower case, without punctuation, its
/// Polish letters kept ("kąt" is not "kot", nor "kat").
fn key(word: &str) -> String {
    crate::tiles::fold(word)
}

/// The built-in pairs with one of these words (as [`key`]s).
fn built_in_with(keys: &HashSet<String>) -> Vec<SoundPair> {
    built_in().into_iter().filter(|p| keys.contains(&key(&p.a)) || keys.contains(&key(&p.b))).collect()
}

/// A word and its own near neighbour, as a pair; None without one.
fn own_pair(w: &WordRow) -> Option<SoundPair> {
    let near = w.near.as_ref()?;
    Some(SoundPair { id: None, label: label_for(&w.pl, &near.pl), a: w.pl.clone(), a_en: w.meaning.clone(), b: near.pl.clone(), b_en: near.en.clone() })
}

/// A round from the pairs found: own neighbours first, then built-in pairs,
/// each in a random order, the same two words once; at most [`ROUND`].
fn pick(mut own: Vec<SoundPair>, mut built: Vec<SoundPair>, rng: &mut impl rand::Rng) -> Vec<SoundPair> {
    own.shuffle(rng);
    built.shuffle(rng);
    let mut pairs: Vec<SoundPair> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for pair in own.into_iter().chain(built) {
        let (a, b) = (key(&pair.a), key(&pair.b));
        if seen.insert(if a <= b { (a, b) } else { (b, a) }) {
            pairs.push(pair);
        }
    }
    pairs.truncate(ROUND);
    pairs
}

/// The whole words of some sentences, as [`key`]s.
fn words_in(sentences: &[&str]) -> HashSet<String> {
    sentences
        .iter()
        .flat_map(|s| s.split_whitespace())
        .map(|token| key(split_punctuation(token).1))
        .filter(|word| !word.is_empty())
        .collect()
}

/// Every built-in word a lesson's round could say, for words and sentences:
/// both words of each built-in pair with one of the words, or with a word
/// of one of the sentences. For keeping a course's audio ready (offline.rs).
// Spec: OFF-3
pub fn spoken_for(words: &[String], sentences: &[String]) -> Vec<String> {
    let texts: Vec<&str> = sentences.iter().map(String::as_str).collect();
    let mut keys = words_in(&texts);
    keys.extend(words.iter().map(|w| key(w)));
    built_in_with(&keys).into_iter().flat_map(|p| [p.a, p.b]).collect()
}

/// The pairs for a words lesson, each with one of its words: a word's own
/// near neighbour, or a built-in pair that has the word itself; at most
/// [`ROUND`], none when nothing matches.
// Spec: SPK-9
pub fn for_words(words: &[&WordRow], rng: &mut impl rand::Rng) -> Vec<SoundPair> {
    let keys: HashSet<String> = words.iter().map(|w| key(&w.pl)).collect();
    pick(words.iter().filter_map(|w| own_pair(w)).collect(), built_in_with(&keys), rng)
}

/// The pairs for a sentences lesson, each with a whole word of one of its
/// sentences: a built-in pair that has the word, or the near neighbour of
/// one of `words` (its course's) where that word stands in a sentence, as
/// it is or in a form the sentence's endings give for it; at most
/// [`ROUND`], none when nothing matches.
// Spec: SPK-11
pub fn for_sentences(sentences: &[&SentenceRow], words: &[WordRow], rng: &mut impl rand::Rng) -> Vec<SoundPair> {
    let texts: Vec<&str> = sentences.iter().map(|s| s.pl.as_str()).collect();
    let tokens = words_in(&texts);
    // Each sentence as its words joined by one space, padded, so a word of
    // several ("dzień dobry") is found whole.
    let lines: Vec<String> = texts.iter().map(|t| format!(" {} ", key(t))).collect();
    let bases: HashSet<String> = sentences
        .iter()
        .flat_map(|s| &s.endings)
        .filter(|e| tokens.contains(&key(&e.form)))
        .map(|e| key(&e.base))
        .collect();
    let stands = |w: &WordRow| {
        let k = key(&w.pl);
        !k.is_empty() && (bases.contains(&k) || lines.iter().any(|l| l.contains(&format!(" {k} "))))
    };
    let own = words.iter().filter(|w| stands(w)).filter_map(own_pair).collect();
    pick(own, built_in_with(&tokens), rng)
}

/// One card: the app says one of the pair; which was it? The two words are
/// the options, in the pair's order (so the card reads the same each time);
/// `pairs` carries both with their meanings, for after.
pub fn exercise(pair: &SoundPair, lesson_id: LessonId, rng: &mut impl rand::Rng) -> Exercise {
    let (said, said_en) = if rng.random_bool(0.5) { (&pair.a, &pair.a_en) } else { (&pair.b, &pair.b_en) };
    Exercise {
        key: format!("p{lesson_id}-{}-{}-sound", pair.a, pair.b),
        kind: "soundPair".into(),
        item_kind: "set".into(),
        item_id: lesson_id.to_string(),
        is_new: false,
        prompt: pair.label.clone(),
        hint: String::new(),
        answer: said.clone(),
        options: vec![pair.a.clone(), pair.b.clone()],
        tokens: vec![],
        pl: said.clone(),
        meaning: said_en.clone(),
        gaps: vec![],
        pairs: vec![
            Pair { pl: pair.a.clone(), en: pair.a_en.clone(), image: None },
            Pair { pl: pair.b.clone(), en: pair.b_en.clone(), image: None },
        ],
        image: None,
        option_images: vec![],
        context: vec![],
        endings: vec![],
        scene: None,
        story: None,
        reply: None,
        explanation: String::new(),
    }
}

/// A words lesson's round of sound pairs.
// Spec: SPK-9
pub fn round(words: &[&WordRow], lesson_id: LessonId, rng: &mut impl rand::Rng) -> Vec<Exercise> {
    for_words(words, rng).iter().map(|pair| exercise(pair, lesson_id, rng)).collect()
}

/// A sentences lesson's round of sound pairs.
// Spec: SPK-11
pub fn sentence_round(sentences: &[&SentenceRow], words: &[WordRow], lesson_id: LessonId, rng: &mut impl rand::Rng) -> Vec<Exercise> {
    for_sentences(sentences, words, rng).iter().map(|pair| exercise(pair, lesson_id, rng)).collect()
}

/// What to do to make a sound: its spellings, and a word of advice for when
/// it was wanted but something else was heard.
struct Sound {
    spellings: &'static [&'static str],
    advice: &'static str,
}

/// Two sounds a learner's mouth runs together, as a speaking card hears
/// them: the same contrasts as the pairs above (and their labels, so a tip
/// can play the pair), plus a few that only matter when speaking.
struct Confusion {
    label: &'static str,
    a: Sound,
    b: Sound,
}

const FRONT_U: &str = "round your lips as for “oo”, but push the tongue forward as for “ee”";
const BACK_OU: &str = "keep the tongue back for a round “oo” sound, as in “food”";
const CLOSED_E: &str = "try a tighter é: lips slightly spread, higher than in “bed”";
const OPEN_E: &str = "open the jaw a touch for è, like the e in “bed”";
const NASAL_AN: &str = "let the an/en ring open through the nose, jaw relaxed";
const NASAL_ON: &str = "round the lips tightly and let the on ring through the nose";
const NASAL_IN: &str = "spread the lips slightly and let the in/ain ring through the nose";
const SHARP_S: &str = "keep a crisp voiceless s, with no buzz in the throat";
const BUZZ_Z: &str = "let the s buzz like a z between vowels";
const SOFT_CH: &str = "try a soft ch, like the sh in “shoe”";
const SOFT_J: &str = "let the j buzz softly, like the s in “pleasure”";

const CONFUSIONS: &[Confusion] = &[
    Confusion { label: "u or ou", a: Sound { spellings: &["u"], advice: FRONT_U }, b: Sound { spellings: &["ou"], advice: BACK_OU } },
    Confusion { label: "é or è", a: Sound { spellings: &["é"], advice: CLOSED_E }, b: Sound { spellings: &["è", "ê", "ai"], advice: OPEN_E } },
    Confusion { label: "an or on", a: Sound { spellings: &["an", "en"], advice: NASAL_AN }, b: Sound { spellings: &["on"], advice: NASAL_ON } },
    Confusion { label: "in or an", a: Sound { spellings: &["in", "ain", "ein"], advice: NASAL_IN }, b: Sound { spellings: &["an", "en"], advice: NASAL_AN } },
    Confusion { label: "in or on", a: Sound { spellings: &["in", "ain", "ein"], advice: NASAL_IN }, b: Sound { spellings: &["on"], advice: NASAL_ON } },
    Confusion { label: "s or z", a: Sound { spellings: &["ss"], advice: SHARP_S }, b: Sound { spellings: &["s", "z"], advice: BUZZ_Z } },
    Confusion { label: "ch or j", a: Sound { spellings: &["ch"], advice: SOFT_CH }, b: Sound { spellings: &["j"], advice: SOFT_J } },
    Confusion {
        label: "eu or ou",
        a: Sound { spellings: &["eu", "œu"], advice: "round the lips while saying “eh” for French eu" },
        b: Sound { spellings: &["ou"], advice: BACK_OU },
    },
    Confusion {
        label: "b or v",
        a: Sound { spellings: &["b"], advice: "close both lips cleanly for b" },
        b: Sound { spellings: &["v"], advice: "rest the upper teeth lightly on the lower lip for v" },
    },
    Confusion {
        label: "p or b",
        a: Sound { spellings: &["p"], advice: "keep p crisp and unvoiced, without buzzing" },
        b: Sound { spellings: &["b"], advice: "voice the b lightly in the throat" },
    },
];

/// A word said that was heard as another, and the sound that likely did it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SoundTip {
    /// The word as it should be: "szyć".
    pub word: String,
    /// What was heard: "żyć".
    pub heard: String,
    /// The contrast: "ż or sz".
    pub label: String,
    /// What to try: "try a sharper sz, with no buzz in the throat".
    pub advice: String,
    /// A built-in pair of the contrast, to hear side by side; None when the
    /// contrast has none.
    pub pair: Option<SoundPair>,
}

/// Whether `heard` is `word` with one sound of `want` said as `got`.
fn swapped(word: &str, heard: &str, want: &Sound, got: &Sound) -> bool {
    want.spellings.iter().any(|w| {
        word.match_indices(w).any(|(at, _)| {
            got.spellings.iter().any(|g| {
                let candidate = format!("{}{g}{}", &word[..at], &word[at + w.len()..]);
                candidate == heard
            })
        })
    })
}

/// Why `word` may have been heard as `heard`: the first known contrast that
/// turns the one into the other by a single sound, with the advice for the
/// sound that was wanted. None when the two differ otherwise (a different
/// word, an ending, more than one sound).
pub fn misheard(word: &str, heard: &str) -> Option<SoundTip> {
    let (w, h) = (word.to_lowercase(), heard.to_lowercase());
    if w == h || w.is_empty() || h.is_empty() {
        return None;
    }
    CONFUSIONS.iter().find_map(|c| {
        let want = if swapped(&w, &h, &c.a, &c.b) {
            &c.a
        } else if swapped(&w, &h, &c.b, &c.a) {
            &c.b
        } else {
            return None;
        };
        Some(SoundTip {
            word: word.into(),
            heard: heard.into(),
            label: c.label.into(),
            advice: want.advice.into(),
            pair: built_in().into_iter().find(|p| p.label == c.label),
        })
    })
}

/// Which known contrast tells `word` from `heard`, and which way: the
/// contrast's label, the spelling in the word and the one heard in its
/// place ("sz or ś", "ś", "sz" for "prosię" heard as "proszę"). For the
/// learning log (mistakes.rs): a sound pair missed, a word misheard.
pub fn swap(word: &str, heard: &str) -> Option<Swap> {
    let (w, h) = (word.to_lowercase(), heard.to_lowercase());
    if w == h || w.is_empty() || h.is_empty() {
        return None;
    }
    let find = |want: &Sound, got: &Sound| -> Option<(String, String)> {
        want.spellings.iter().find_map(|ws| {
            w.match_indices(ws).find_map(|(at, _)| {
                got.spellings.iter().find_map(|gs| {
                    let candidate = format!("{}{gs}{}", &w[..at], &w[at + ws.len()..]);
                    (candidate == h).then(|| ((*ws).to_string(), (*gs).to_string()))
                })
            })
        })
    };
    CONFUSIONS.iter().find_map(|c| {
        let (said, got) = find(&c.a, &c.b).or_else(|| find(&c.b, &c.a))?;
        Some(Swap { label: c.label.into(), said, heard: got })
    })
}

/// A contrast and which way it went (see [`swap`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Swap {
    pub label: String,
    pub said: String,
    pub heard: String,
}

/// Whether two spellings sound the same in French (au/eau/o, ph/f, etc.),
/// so a word heard with an equivalent spelling was said right.
pub fn sound_alike(a: &str, b: &str) -> bool {
    let fold = |s: &str| {
        s.to_lowercase()
            .replace("eau", "o")
            .replace("au", "o")
            .replace("ph", "f")
            .replace("ain", "in")
            .replace("ein", "in")
            .replace("aim", "in")
    };
    fold(a) == fold(b)
}

/// A word's near neighbour as the tutor gave it, cleaned: one real word,
/// not the word itself (letters folded). None to leave it out.
pub fn clean_near(pl: &str, near: &str) -> Option<String> {
    let near = crate::text::clean(near);
    let single = !near.is_empty() && !near.contains(char::is_whitespace);
    (single && near.to_lowercase() != pl.to_lowercase()).then_some(near)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    fn row(pl: &str, near: Option<(&str, &str)>) -> WordRow {
        WordRow {
            id: WordId::new(),
            pl: pl.into(),
            meaning: format!("{pl} in English"),
            pos: "n-f".into(),
            reps: 0,
            image: None,
            near: near.map(|(pl, en)| crate::session::Near { pl: pl.into(), en: en.into() }),
            familiarity: 0,
        }
    }

    #[test]
    fn built_in_pairs_are_real_pairs_with_ids_the_same_everywhere() {
        let pairs = built_in();
        assert!(pairs.len() >= 15);
        for p in &pairs {
            assert_ne!(p.a.to_lowercase(), p.b.to_lowercase());
            assert!(!p.a_en.is_empty() && !p.b_en.is_empty());
            assert_eq!(p.id, Some(pair_id(&p.a, &p.b)));
        }
        let ids: std::collections::HashSet<_> = pairs.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), pairs.len(), "no two pairs share an id");
    }

    #[test]
    fn the_contrast_is_named() {
        assert_eq!(label_for("rue", "roue"), "u or ou");
        assert_eq!(label_for("pré", "près"), "é or è");
        assert_eq!(label_for("poisson", "poison"), "s or z");
        assert_eq!(label_for("mer", "lac"), "Listen closely");
    }

    fn sentence(pl: &str, endings: &[(&str, &str)]) -> SentenceRow {
        SentenceRow {
            id: SentenceId::new(),
            pl: pl.into(),
            meaning: String::new(),
            endings: endings.iter().map(|(form, base)| crate::tiles::Ending { form: (*form).into(), base: (*base).into(), wrong: vec![] }).collect(),
            familiarity: 0,
        }
    }

    // Spec: SPK-9
    #[test]
    fn a_words_lesson_plays_only_pairs_with_its_own_words() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        // "maison" shares sounds with built-in pairs but is in none, and has
        // no neighbour: no round.
        let plain = [row("maison", None), row("table", None)];
        let refs: Vec<&WordRow> = plain.iter().collect();
        assert!(for_words(&refs, &mut rng).is_empty());
        assert!(round(&refs, LessonId::new(), &mut rng).is_empty());
        // A word that is itself in a built-in pair gets that pair.
        let own = [row("maison", None), row("Rue", None)];
        let refs: Vec<&WordRow> = own.iter().collect();
        let pairs = for_words(&refs, &mut rng);
        assert_eq!(pairs.len(), 1);
        assert_eq!((pairs[0].a.as_str(), pairs[0].b.as_str()), ("rue", "roue"));
        assert!(pairs[0].id.is_some());
        let card = exercise(&pairs[0], LessonId::new(), &mut rng);
        assert!(card.options.contains(&card.answer));
        assert_eq!(card.options, [pairs[0].a.clone(), pairs[0].b.clone()]);
        // A near neighbour is used, first, and not again as the built-in pair
        // of the same two words.
        let near = [row("café", None), row("rue", Some(("roue", "wheel"))), row("lait", None)];
        let refs: Vec<&WordRow> = near.iter().collect();
        let pairs = for_words(&refs, &mut rng);
        assert_eq!(pairs.len(), 1);
        assert_eq!((pairs[0].a.as_str(), pairs[0].b.as_str(), pairs[0].id), ("rue", "roue", None));
    }

    // Spec: SPK-9, SPK-11
    #[test]
    fn a_round_has_at_most_round_pairs() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(3);
        let many = [row("rue", None), row("vin", None), row("pain", None), row("deux", Some(("doux", "soft")))];
        let refs: Vec<&WordRow> = many.iter().collect();
        assert_eq!(for_words(&refs, &mut rng).len(), ROUND);
        let s = [sentence("Tu as du pain, du vin et deux roues.", &[])];
        let refs: Vec<&SentenceRow> = s.iter().collect();
        assert_eq!(for_sentences(&refs, &[], &mut rng).len(), ROUND);
    }

    // Spec: SPK-11
    #[test]
    fn a_sentences_lesson_plays_pairs_with_words_of_its_sentences() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(11);
        // "rue" stands in a sentence: a built-in pair with "rue".
        let s = [sentence("La rue est calme.", &[])];
        let refs: Vec<&SentenceRow> = s.iter().collect();
        let pairs = for_sentences(&refs, &[], &mut rng);
        assert!(!pairs.is_empty() && pairs.len() <= ROUND);
        assert!(pairs.iter().all(|p| p.a == "rue"), "{pairs:?}");
        // Whole words only: "ruelle" is not "rue", and shared sounds bring nothing.
        let none = [sentence("La ruelle est calme, Camille lit.", &[])];
        let refs: Vec<&SentenceRow> = none.iter().collect();
        assert!(for_sentences(&refs, &[], &mut rng).is_empty());
        let plain = [sentence("La table.", &[])];
        let refs: Vec<&SentenceRow> = plain.iter().collect();
        assert!(sentence_round(&refs, &[], LessonId::new(), &mut rng).is_empty());
        // A course word's near neighbour, where the word stands in a sentence,
        // as it is or in a form its endings give; not where it doesn't.
        let words = [row("rue", Some(("roue", "wheel"))), row("boire", Some(("voir", "to see")))];
        let said = |pl: &str, endings: &[(&str, &str)], rng: &mut rand::rngs::StdRng| {
            let s = [sentence(pl, endings)];
            let refs: Vec<&SentenceRow> = s.iter().collect();
            for_sentences(&refs, &words, rng).into_iter().map(|p| format!("{}/{}", p.a, p.b)).collect::<Vec<_>>()
        };
        assert_eq!(said("Dans la rue, je bois.", &[("bois", "boire")], &mut rng).len(), 2);
        assert_eq!(said("Je bois.", &[("bois", "boire")], &mut rng), ["boire/voir"]);
        assert!(said("Je bois.", &[], &mut rng).is_empty(), "no form given: no match");
        assert_eq!(said("Dans la rue !", &[], &mut rng), ["rue/roue"]);
    }

    #[test]
    fn a_near_word_is_one_other_word() {
        assert_eq!(clean_near("rue", " roue "), Some("roue".into()));
        assert_eq!(clean_near("rue", "Rue"), None);
        assert_eq!(clean_near("rue", "two words"), None);
        assert_eq!(clean_near("rue", ""), None);
    }

    #[test]
    fn a_word_heard_as_another_names_the_sound() {
        let tip = misheard("rue", "roue").expect("u heard as ou");
        assert_eq!(tip.label, "u or ou");
        assert!(tip.advice.contains("round your lips"), "{}", tip.advice);
        assert!(tip.pair.is_some(), "the contrast has a pair to hear");
        let tip = misheard("roue", "rue").unwrap();
        assert!(tip.advice.contains("tongue back"));
        assert_eq!(misheard("poisson", "poison").unwrap().label, "s or z");
        assert_eq!(misheard("vent", "vont").unwrap().label, "an or on");
        assert_eq!(misheard("pain", "pan").unwrap().label, "in or an");
        assert_eq!(misheard("tin", "ton").unwrap().label, "in or on");
        assert_eq!(misheard("deux", "doux").unwrap().label, "eu or ou");
        assert_eq!(misheard("bain", "vain").unwrap().label, "b or v");
        assert_eq!(misheard("pain", "bain").unwrap().label, "p or b");
        // Not a sound: another word, another ending, or the same word.
        assert_eq!(misheard("café", "thé"), None);
        assert_eq!(misheard("table", "Table"), None);
    }

    #[test]
    fn spellings_of_one_sound_sound_alike() {
        assert!(sound_alike("eau", "au"));
        assert!(sound_alike("photo", "foto"));
        assert!(sound_alike("faim", "fin"));
        assert!(!sound_alike("rue", "roue"));
    }
}
