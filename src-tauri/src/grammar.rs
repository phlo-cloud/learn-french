//! Grammar tags: the structures of French a word or sentence shows —
//! articles and partitives, gender and number agreement, verb tenses and moods,
//! pronouns, prepositions, negation, questions, elision and contractions… A
//! curated list kept here, like the built-in sound pairs: each tag's id is
//! derived from its key (DATA.md), the same on every device, and nothing is
//! written for the list itself.
//!
//! Words and sentences are linked to tags (`word_grammar`,
//! `sentence_grammar`). The tutor tags what it makes (`grammar` on a word or
//! sentence in its tools); older items are tagged only when the learner asks
//! it to ("Tag the grammar in your courses" on the Structures page) — never
//! filled in behind their back (PRINCIPLES.md #4).

use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::db::Conn;
use crate::error::{Error, Result};
#[allow(unused_imports)]
use crate::ids::*;
use crate::schema::{sentence_grammar, word_grammar};

/// One structure: its key (what the tutor writes), its English name, the
/// group it is listed under, and a line on what it is.
#[derive(Debug)]
pub struct Tag {
    pub key: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub explain: &'static str,
}

const fn tag(key: &'static str, name: &'static str, group: &'static str, explain: &'static str) -> Tag {
    Tag { key, name, group, explain }
}

const ARTICLES: &str = "Articles and determiners";
const PREPS: &str = "Prepositions";
const VERBS: &str = "Verbs and tenses";
const PERSON: &str = "Person and pronouns";
const NOUNS: &str = "Nouns and agreement";
const NUMBERS: &str = "Numbers and time";
const QUESTIONS: &str = "Questions";
const FORMS: &str = "Word formation";
const SENTENCE: &str = "Sentences";

/// Every tag, in the order they are listed.
pub const TAGS: &[Tag] = &[
    // Articles and determiners
    tag("definite-article", "Definite articles (le, la, l', les)", ARTICLES, "The specific thing or a general category (le café, la maison, l'eau, les amis)."),
    tag("indefinite-article", "Indefinite articles (un, une, des)", ARTICLES, "A, an, or some countable things (un livre, une table, des pommes)."),
    tag("partitive-article", "Partitive articles (du, de la, de l')", ARTICLES, "Some of an uncountable noun (du pain, de la confiture, de l'eau)."),
    tag("de-after-negation", "de after negation", ARTICLES, "un, une, des, du, de la become de or d' after ne… pas (Je n'ai pas de temps)."),
    tag("de-after-quantity", "de after quantities", ARTICLES, "After beaucoup, peu, trop, assez, un verre: beaucoup de monde, un verre d'eau."),
    tag("contraction-au", "Contractions au / aux", ARTICLES, "à + le → au, à + les → aux (au café, aux États-Unis)."),
    tag("contraction-du", "Contractions du / des", ARTICLES, "de + le → du, de + les → des (près du parc, le nom des rues)."),
    tag("elision", "Elision (l', d', j', n', qu')", ARTICLES, "Dropping a final vowel before a vowel or mute h (l'hôtel, j'aime, d'accord)."),
    tag("demonstratives", "Demonstratives (ce, cet, cette, ces)", ARTICLES, "This or that before a noun: ce livre, cet homme, cette rue, ces fleurs."),
    tag("possessives", "Possessives (mon, ma, mes…)", ARTICLES, "Agree with the thing owned, not the owner; mon/ton/son before feminine vowels (mon amie)."),
    // Prepositions
    tag("prep-a", "à (to, at, in)", PREPS, "To a city or place, at a time, or manner: à Paris, à huit heures, à pied."),
    tag("prep-de", "de (of, from, about)", PREPS, "Origin, possession, or topic: venir de Lyon, le sac de Camille, parler de France."),
    tag("prep-en", "en (in, to, by)", PREPS, "Feminine countries, months, transport, material: en France, en été, en train."),
    tag("prep-dans", "dans (inside, in)", PREPS, "Inside a space, or after a stretch of time: dans la cuisine, dans dix minutes."),
    tag("prep-chez", "chez (at someone's place)", PREPS, "At someone's home or shop: chez moi, chez le boulanger, chez Sophie."),
    tag("prep-sur-sous", "sur, sous, devant, derrière", PREPS, "Spatial prepositions: sur la table, sous le lit, devant la gare."),
    tag("prep-avec-sans", "avec, sans, pour, par", PREPS, "With, without, for, by: avec du lait, sans sucre, pour toi, par la fenêtre."),
    tag("prep-depuis-pendant", "depuis, pendant, il y a", PREPS, "Duration and past points: depuis deux ans, pendant une heure, il y a trois jours."),
    tag("verb-a-infinitive", "Verb + à + infinitive", PREPS, "Verbs that link to an infinitive with à: commencer à, apprendre à, aider à."),
    tag("verb-de-infinitive", "Verb + de + infinitive", PREPS, "Verbs that link to an infinitive with de: essayer de, oublier de, décider de."),
    // Verbs and tenses
    tag("present", "Present tense (présent)", VERBS, "What happens now, habitually, or is currently underway: je parle, nous allons."),
    tag("passe-compose-avoir", "Passé composé with avoir", VERBS, "Completed past actions with avoir + past participle: j'ai mangé, tu as vu."),
    tag("passe-compose-etre", "Passé composé with être", VERBS, "Movement, change of state, and reflexive verbs take être and agree: elle est allée."),
    tag("imparfait", "Imparfait", VERBS, "Ongoing past states, descriptions, and habits: il faisait beau, j'habitais à Lyon."),
    tag("passe-vs-imparfait", "Passé composé vs imparfait", VERBS, "Background state (imparfait) interrupted by a finished event (passé composé)."),
    tag("futur-proche", "Near future (futur proche)", VERBS, "aller + infinitive for what is about to happen: je vais partir, on va manger."),
    tag("futur-simple", "Simple future (futur simple)", VERBS, "Will happen: je parlerai, nous irons, il fera beau demain."),
    tag("passe-recent", "Recent past (venir de)", VERBS, "venir de + infinitive for what just happened: je viens d'arriver."),
    tag("conditional", "Conditional (conditionnel)", VERBS, "Polite requests and hypotheticals: je voudrais un café, tu pourrais venir."),
    tag("subjunctive", "Subjunctive (subjonctif)", VERBS, "After necessity, doubt, wish or emotion: il faut que tu viennes, je veux qu'il sache."),
    tag("imperative", "Imperative (impératif)", VERBS, "Commands and invitations without a subject pronoun: Écoute ! Allons-y ! Parlez !"),
    tag("infinitive", "Infinitive", VERBS, "The dictionary form of a verb, after another verb or preposition: j'aime lire, pour dormir."),
    tag("conj-er", "-er verbs (1st group)", VERBS, "Regular -er verbs like parler, aimer, habiter: -e, -es, -e, -ons, -ez, -ent."),
    tag("conj-ir", "-ir verbs (2nd group)", VERBS, "Regular -ir verbs like finir, choisir: -is, -is, -it, -issons, -issez, -issent."),
    tag("conj-re", "-re and irregular verbs", VERBS, "Verbs like vendre, prendre, dire, faire, venir, mettre."),
    tag("etre", "être (to be)", VERBS, "je suis, tu es, il/elle est, nous sommes, vous êtes, ils/elles sont."),
    tag("avoir", "avoir (to have)", VERBS, "j'ai, tu as, il/elle a, nous avons, vous avez, ils/elles ont — and idioms like avoir faim."),
    tag("aller", "aller (to go)", VERBS, "je vais, tu vas, il va, nous allons, vous allez, ils vont — also for how you feel (ça va)."),
    tag("faire", "faire (to do / make)", VERBS, "je fais, tu fais, il fait, nous faisons, vous faites, ils font — weather and activities."),
    tag("pronominal", "Pronominal verbs (se…)", VERBS, "Reflexive or reciprocal verbs with me, te, se, nous, vous: je m'appelle, elle se lève."),
    tag("modal", "Modal verbs (pouvoir, vouloir, devoir)", VERBS, "Followed directly by an infinitive: je peux venir, il doit travailler, je veux voir."),
    // Person and pronouns
    tag("person-1sg", "je (1st person singular)", PERSON, "I: je parle, j'habite, je suis."),
    tag("person-2sg", "tu (2nd person singular)", PERSON, "Informal singular you: tu parles, tu viens."),
    tag("person-3sg", "il, elle, on (3rd person singular)", PERSON, "He, she, it, or conversational 'we' (on): il mange, elle lit, on y va."),
    tag("person-1pl", "nous (1st person plural)", PERSON, "We: nous parlons, nous sommes."),
    tag("person-2pl", "vous (2nd person plural / polite)", PERSON, "Plural you or polite singular you: vous parlez, vous avez."),
    tag("person-3pl", "ils, elles (3rd person plural)", PERSON, "They (ils for mixed/masculine, elles for all-feminine): ils arrivent, elles lisent."),
    tag("tu-vs-vous", "tu vs vous (register)", PERSON, "tu with friends and family; vous with strangers, elders, or in shops and offices."),
    tag("direct-object-pronoun", "Direct object pronouns (le, la, les)", PERSON, "Sit before the verb: je le vois, nous les connaissons, tu m'entends."),
    tag("indirect-object-pronoun", "Indirect object pronouns (lui, leur)", PERSON, "To/for someone, before the verb: je lui parle, elle leur écrit."),
    tag("pronoun-y-en", "Pronouns y and en", PERSON, "y replaces à + place/thing (j'y vais); en replaces de + noun or quantity (j'en veux deux)."),
    tag("stressed-pronouns", "Stressed pronouns (moi, toi, lui, elle)", PERSON, "After prepositions, c'est, or for emphasis: avec moi, chez lui, moi aussi."),
    // Nouns and agreement
    tag("gender", "Noun gender (masculine / feminine)", NOUNS, "Every noun is masculine or feminine: le pain, la table, un café, une rue."),
    tag("plural", "Plural nouns", NOUNS, "Usually -s (silent), or -x after -eau/-eu/-al: des livres, des gâteaux, des journaux."),
    tag("adjective-agreement", "Adjective agreement", NOUNS, "Adjectives match their noun in gender and number: un grand café, une grande table."),
    tag("adjective-position", "Adjective position", NOUNS, "Most adjectives follow the noun (un café noir); short common ones precede it (un petit chat)."),
    // Word formation
    tag("comparison", "Comparative and superlative", FORMS, "plus… que, moins… que, aussi… que, le plus…; irregular meilleur and mieux."),
    tag("adverbs", "Adverbs (-ment)", FORMS, "Often formed from the feminine adjective + -ment: lent → lentement, vrai → vraiment."),
    tag("liaison", "Liaison", FORMS, "Pronouncing a normally silent final consonant before a vowel: les amis, un petit enfant."),
    // Numbers and time
    tag("numbers", "Numbers", NUMBERS, "Counting from un to mille, including soixante-dix (70), quatre-vingts (80), quatre-vingt-dix (90)."),
    tag("ordinals", "Ordinal numbers", NUMBERS, "premier/première, deuxième, troisième… for floors, order, and the 1st of the month."),
    tag("time-dates", "Time and dates", NUMBERS, "Il est huit heures et demie, le quinze mai, lundi matin."),
    // Questions
    tag("question-words", "Question words", QUESTIONS, "qui, que/quoi, où, quand, comment, pourquoi, combien, quel/quelle."),
    tag("est-ce-que", "Questions with est-ce que", QUESTIONS, "Neutral yes/no or open questions: Est-ce que tu viens ? Où est-ce qu'il habite ?"),
    tag("inversion", "Question inversion", QUESTIONS, "Formal verb-subject inversion: Avez-vous le temps ? Que fait-elle ?"),
    // Sentences
    tag("negation", "Negation (ne… pas / jamais / rien)", SENTENCE, "Two-part negation wrapping the verb: je ne sais pas, il ne dit rien, elle ne vient jamais."),
    tag("il-y-a", "il y a / c'est / il est", SENTENCE, "There is/are (il y a un parc), identifying (c'est mon ami), describing (il est grand)."),
    tag("relative-pronouns", "Relative pronouns (qui, que, où, dont)", SENTENCE, "Linking clauses: le livre qui est sur la table, le café que j'aime, la ville où je vis."),
    tag("subordinate", "Linking clauses", SENTENCE, "parce que, mais, quand, si, donc, pour que: connecting ideas smoothly."),
    tag("politeness", "Polite phrases", SENTENCE, "s'il vous plaît, merci, excusez-moi, je voudrais: asking politely."),
];

/// A tag's id: derived from its key, so it is the same everywhere.
pub fn id_of(key: &str) -> GrammarTagId {
    GrammarTagId::derived("grammar-tag", key)
}

/// Every tag's key, for the tutor's tool schemas (an enum).
pub fn keys() -> Vec<&'static str> {
    TAGS.iter().map(|t| t.key).collect()
}

pub fn by_key(key: &str) -> Option<&'static Tag> {
    let key = key.trim().to_lowercase();
    TAGS.iter().find(|t| t.key == key)
}

pub fn by_id(id: GrammarTagId) -> Option<&'static Tag> {
    TAGS.iter().find(|t| id_of(t.key) == id)
}

/// A tag as the screens and the tutor see it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TagInfo {
    pub id: GrammarTagId,
    pub key: String,
    pub name: String,
    pub group: String,
    pub explain: String,
}

impl From<&Tag> for TagInfo {
    fn from(t: &Tag) -> Self {
        TagInfo { id: id_of(t.key), key: t.key.into(), name: t.name.into(), group: t.group.into(), explain: t.explain.into() }
    }
}

/// The tags given, checked: every key must be one of the list (the error
/// names the unknown ones, so the tutor can correct itself); duplicates
/// are dropped. At most eight: a tag says what the item is *for*.
pub fn validate(keys: &[String]) -> Result<Vec<&'static Tag>> {
    let mut kept: Vec<&'static Tag> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();
    for key in keys {
        match by_key(key) {
            Some(tag) if !kept.iter().any(|k| k.key == tag.key) => kept.push(tag),
            Some(_) => {}
            None => unknown.push(key.clone()),
        }
    }
    if !unknown.is_empty() {
        return Err(Error::msg(format!(
            "Unknown grammar tags: {}. Use only keys from the list (e.g. \"partitive-article\", \"passe-compose-avoir\", \"present\").",
            unknown.join(", ")
        )));
    }
    kept.truncate(8);
    Ok(kept)
}

/// Gives a word its tags (replacing any it had).
pub fn set_word(conn: &mut Conn, word_id: WordId, tags: &[&Tag]) -> Result<()> {
    diesel::delete(word_grammar::table.filter(word_grammar::word_id.eq(word_id))).execute(conn)?;
    for t in tags {
        diesel::insert_or_ignore_into(word_grammar::table)
            .values((word_grammar::word_id.eq(word_id), word_grammar::tag_id.eq(id_of(t.key))))
            .execute(conn)?;
    }
    Ok(())
}

/// Gives a sentence its tags (replacing any it had).
pub fn set_sentence(conn: &mut Conn, sentence_id: SentenceId, tags: &[&Tag]) -> Result<()> {
    diesel::delete(sentence_grammar::table.filter(sentence_grammar::sentence_id.eq(sentence_id))).execute(conn)?;
    for t in tags {
        diesel::insert_or_ignore_into(sentence_grammar::table)
            .values((sentence_grammar::sentence_id.eq(sentence_id), sentence_grammar::tag_id.eq(id_of(t.key))))
            .execute(conn)?;
    }
    Ok(())
}

/// Every tagged item's tags: word or sentence id (as text) → tag ids.
pub fn all_links(conn: &mut Conn) -> Result<std::collections::HashMap<String, Vec<GrammarTagId>>> {
    let mut out: std::collections::HashMap<String, Vec<GrammarTagId>> = std::collections::HashMap::new();
    for (word, tag) in word_grammar::table.select((word_grammar::word_id, word_grammar::tag_id)).load::<(WordId, GrammarTagId)>(conn)? {
        out.entry(word.to_string()).or_default().push(tag);
    }
    for (sentence, tag) in sentence_grammar::table
        .select((sentence_grammar::sentence_id, sentence_grammar::tag_id))
        .load::<(SentenceId, GrammarTagId)>(conn)?
    {
        out.entry(sentence.to_string()).or_default().push(tag);
    }
    Ok(out)
}

/// One item the tutor tags (`tag_grammar`): a word or a sentence by id.
#[derive(Debug, Deserialize)]
pub struct TagItem {
    pub id: String,
    #[serde(default)]
    pub grammar: Vec<String>,
}

/// Tags existing words and sentences (the tutor, asked by the learner).
/// Every id and tag is checked first; one bad one fails the whole call (it
/// runs in the tool's transaction), with a message saying which.
pub fn tag_items(conn: &mut Conn, items: &[TagItem]) -> Result<(usize, usize)> {
    if items.len() > 200 {
        return Err(Error::msg("At most 200 items per call: tag the rest in another call."));
    }
    let (mut words, mut sentences) = (0, 0);
    for item in items {
        let tags = validate(&item.grammar)?;
        let id = item.id.trim();
        if id.starts_with("wd_") {
            let word = WordId::parse(id).map_err(|e| Error::msg(e.to_string()))?;
            let exists: i64 = crate::schema::words::table.find(word).count().get_result(conn)?;
            if exists == 0 {
                return Err(Error::msg(format!("No word {id}.")));
            }
            set_word(conn, word, &tags)?;
            words += 1;
        } else {
            let sentence = SentenceId::parse(id).map_err(|_| Error::msg(format!("{id}: give a word (wd_…) or a sentence (sn_…) id.")))?;
            let exists: i64 = crate::schema::sentences::table.find(sentence).count().get_result(conn)?;
            if exists == 0 {
                return Err(Error::msg(format!("No sentence {id}.")));
            }
            set_sentence(conn, sentence, &tags)?;
            sentences += 1;
        }
    }
    Ok((words, sentences))
}

/// How many words and sentences in open courses have no tag yet: what the
/// Structures page's "Tag the grammar" button offers to do.
pub fn untagged_count(conn: &mut Conn) -> Result<i64> {
    let words: i64 = diesel::sql_query(
        "SELECT count(DISTINCT w.id) AS n FROM words w
           JOIN course_lessons cl ON cl.lesson_id = w.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM word_grammar g WHERE g.word_id = w.id)",
    )
    .get_result::<Count>(conn)?
    .n;
    let sentences: i64 = diesel::sql_query(
        "SELECT count(DISTINCT s.id) AS n FROM sentences s
           JOIN course_lessons cl ON cl.lesson_id = s.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM sentence_grammar g WHERE g.sentence_id = s.id)",
    )
    .get_result::<Count>(conn)?
    .n;
    Ok(words + sentences)
}

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    n: i64,
}

/// Untagged words and sentences, a page of them, for the tutor to tag: open
/// courses only, one course when asked.
pub fn untagged(conn: &mut Conn, course_id: Option<CourseId>, limit: i64) -> Result<Vec<(String, String, String, String)>> {
    #[derive(QueryableByName)]
    struct Row {
        #[diesel(sql_type = diesel::sql_types::Text)]
        id: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        pl: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        en: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        course: String,
    }
    let course = course_id.map(|c| c.to_string()).unwrap_or_default();
    let rows: Vec<Row> = diesel::sql_query(
        "SELECT DISTINCT w.id AS id, w.pl AS pl, w.en AS en, c.title_en AS course FROM words w
           JOIN course_lessons cl ON cl.lesson_id = w.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM word_grammar g WHERE g.word_id = w.id) AND (?1 = '' OR c.id = ?1)
         UNION
         SELECT DISTINCT s.id, s.pl, s.en, c.title_en FROM sentences s
           JOIN course_lessons cl ON cl.lesson_id = s.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM sentence_grammar g WHERE g.sentence_id = s.id) AND (?1 = '' OR c.id = ?1)
         ORDER BY course, id LIMIT ?2",
    )
    .bind::<diesel::sql_types::Text, _>(course)
    .bind::<diesel::sql_types::BigInt, _>(limit.clamp(1, 200))
    .load(conn)?;
    Ok(rows.into_iter().map(|r| (r.id, r.pl, r.en, r.course)).collect())
}

/// The vocabulary as the tutor's prompt lists it: key — name, grouped.
pub fn for_tutor() -> String {
    let mut out = String::new();
    let mut group = "";
    for t in TAGS {
        if t.group != group {
            group = t.group;
            out.push_str(&format!("\n  {group}: "));
        } else {
            out.push_str(", ");
        }
        out.push_str(&format!("{} ({})", t.key, t.name));
    }
    out
}

// ---------------------------------------------------------------------------
// Sentences word by word (schema 15)
// ---------------------------------------------------------------------------
//
// The tutor annotates each new sentence token by token: its dictionary
// form (and the learner's word, when they have it), part of speech, case,
// number, gender, person, tense, aspect, mood, and why it has that form
// (`reason`). Every value comes from the lists below; an unknown one fails
// the call by name. Reasons that are grammar tags too ("z-instrumental",
// "negation-genitive") let the Structures page say which words the learner
// gets right or wrong in that structure.

pub const POS: &[(&str, &str)] = &[
    ("noun", "noun"),
    ("verb", "verb"),
    ("adj", "adjective"),
    ("adv", "adverb"),
    ("pron", "pronoun"),
    ("prep", "preposition"),
    ("conj", "conjunction"),
    ("part", "particle"),
    ("num", "numeral"),
    ("interj", "interjection"),
];
pub const CASES_LIST: &[(&str, &str)] = &[
    ("subject", "subject"),
    ("direct-object", "direct object"),
    ("indirect-object", "indirect object"),
    ("stressed", "stressed / prepositional"),
];
pub const NUMBERS_LIST: &[(&str, &str)] = &[("sg", "singular"), ("pl", "plural")];
pub const GENDERS: &[(&str, &str)] = &[
    ("m", "masculine"),
    ("f", "feminine"),
];
pub const PERSONS: &[(&str, &str)] = &[("1", "1st person"), ("2", "2nd person"), ("3", "3rd person")];
pub const TENSES: &[(&str, &str)] = &[
    ("present", "present"),
    ("passe-compose", "passé composé"),
    ("imparfait", "imparfait"),
    ("future", "future"),
];
pub const ASPECTS: &[(&str, &str)] = &[
    ("imperfective", "ongoing / habitual"),
    ("perfective", "completed"),
];
pub const MOODS: &[(&str, &str)] = &[
    ("indicative", "indicative"),
    ("imperative", "imperative"),
    ("conditional", "conditional"),
    ("subjunctive", "subjunctive"),
    ("infinitive", "infinitive"),
    ("participle", "participle"),
];

/// Why a token has its form: the key, how it reads ("de after negation"),
/// and the grammatical role it calls for, when it calls for one.
pub struct Reason {
    pub key: &'static str,
    pub label: &'static str,
    pub case: Option<&'static str>,
}

const fn r(key: &'static str, label: &'static str, case: Option<&'static str>) -> Reason {
    Reason { key, label, case }
}

const SUBJ: Option<&str> = Some("subject");
const DOBJ: Option<&str> = Some("direct-object");
const IOBJ: Option<&str> = Some("indirect-object");
const STR: Option<&str> = Some("stressed");

pub const REASONS: &[Reason] = &[
    r("subject", "subject of the verb", SUBJ),
    r("naming", "c'est… (identifying)", SUBJ),
    r("direct-object", "direct object", DOBJ),
    r("indirect-object", "indirect object (to/for)", IOBJ),
    r("stressed-pronouns", "after a preposition or for emphasis", STR),
    r("de-after-negation", "after negation → de / d'", None),
    r("de-after-quantity", "after a quantity → de / d'", None),
    r("contraction-au", "à + le / les → au / aux", None),
    r("contraction-du", "de + le / les → du / des", None),
    r("elision", "vowel elision before vowel / mute h", None),
    r("partitive-article", "partitive (some of an uncountable noun)", None),
    r("agreement", "agrees in gender and number", None),
    r("passe-compose-etre", "être past participle agrees with subject", None),
    r("infinitive-complement", "after a verb or preposition → infinitive", None),
    r("subjunctive", "triggered by necessity, wish, or doubt → subjunctive", None),
    r("time-expression", "a time expression", None),
    r("dictionary-form", "dictionary form", None),
    r("prep-a", "à (to, at, in)", None),
    r("prep-de", "de (of, from, about)", None),
    r("prep-en", "en (in, to, by)", None),
    r("prep-dans", "dans (inside, in)", None),
    r("prep-chez", "chez (at someone's place)", None),
    r("prep-avec-sans", "avec, sans, pour, par", None),
];

pub fn reason(key: &str) -> Option<&'static Reason> {
    REASONS.iter().find(|r| r.key == key)
}

/// How a token value reads, from any of the lists ("instrumental",
/// "z (with) → instrumental", "plural").
pub fn value_label(field: &str, key: &str) -> String {
    if field == "reason" {
        return reason(key).map_or(key, |r| r.label).to_string();
    }
    let list = match field {
        "pos" => POS,
        "case" => CASES_LIST,
        "number" => NUMBERS_LIST,
        "gender" => GENDERS,
        "person" => PERSONS,
        "tense" => TENSES,
        "aspect" => ASPECTS,
        "mood" => MOODS,
        _ => &[],
    };
    list.iter().find(|(k, _)| *k == key).map_or(key, |(_, l)| l).to_string()
}

/// A sentence's words as tokens are numbered: split at spaces, the
/// punctuation around each taken off, empty ones left out. The same
/// numbering for annotations, the learning log's links (wordlinks.rs) and
/// what the screens show. Each as written, and lowercased.
pub fn words_of(text: &str) -> Vec<(String, String)> {
    text.split_whitespace()
        .map(|t| crate::session::split_punctuation(t).1)
        .filter(|w| !w.is_empty())
        .map(|w| (w.to_string(), w.to_lowercase()))
        .collect()
}

/// One token as the tutor gives it.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct TokenIn {
    pub form: String,
    #[serde(default)]
    pub lemma: String,
    /// The learner's word it is, when the tutor knows it (wd_…).
    #[serde(default)]
    pub word_id: Option<String>,
    #[serde(default)]
    pub pos: String,
    #[serde(default)]
    pub case: String,
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub gender: String,
    #[serde(default)]
    pub person: String,
    #[serde(default)]
    pub tense: String,
    #[serde(default)]
    pub aspect: String,
    #[serde(default)]
    pub mood: String,
    #[serde(default)]
    pub reason: String,
}

/// A token as kept and read back.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Queryable, Selectable)]
#[diesel(table_name = crate::schema::sentence_tokens)]
#[serde(rename_all = "camelCase")]
pub struct Token {
    pub position: i64,
    pub form: String,
    pub lemma: String,
    pub word_id: Option<WordId>,
    pub pos: String,
    #[diesel(column_name = gram_case)]
    pub case: String,
    pub number: String,
    pub gender: String,
    pub person: String,
    pub tense: String,
    pub aspect: String,
    pub mood: String,
    pub reason: String,
}

/// Checks a sentence's tokens: one per word, in order, each form the
/// sentence's word there; every value from its list (named when it is
/// not); a reason that calls for a case agrees with the token's case; a
/// word id is a word's. Values are lowercased and trimmed.
pub fn validate_tokens(conn: &mut Conn, pl: &str, tokens: &[TokenIn]) -> Result<Vec<Token>> {
    let words = words_of(pl);
    if tokens.len() != words.len() {
        let listed: Vec<&str> = words.iter().map(|(w, _)| w.as_str()).collect();
        return Err(Error::msg(format!(
            "\"{pl}\" has {} words ({}), but {} tokens were given: give one token per word, in order, without punctuation.",
            words.len(),
            listed.join(", "),
            tokens.len()
        )));
    }
    let lists: [(&str, &[(&str, &str)]); 8] = [
        ("pos", POS),
        ("case", CASES_LIST),
        ("number", NUMBERS_LIST),
        ("gender", GENDERS),
        ("person", PERSONS),
        ("tense", TENSES),
        ("aspect", ASPECTS),
        ("mood", MOODS),
    ];
    let mut out = Vec::with_capacity(tokens.len());
    for (i, (tok, (written, lower))) in tokens.iter().zip(&words).enumerate() {
        let n = i + 1;
        if crate::session::split_punctuation(tok.form.trim()).1.to_lowercase() != *lower {
            return Err(Error::msg(format!("Token {n} of \"{pl}\" is \"{}\", but the word there is \"{written}\".", tok.form)));
        }
        let clean = |v: &str| v.trim().to_lowercase();
        let values = [&tok.pos, &tok.case, &tok.number, &tok.gender, &tok.person, &tok.tense, &tok.aspect, &tok.mood].map(|v| clean(v));
        for ((field, list), value) in lists.iter().zip(&values) {
            if !value.is_empty() && !list.iter().any(|(k, _)| k == value) {
                let allowed: Vec<&str> = list.iter().map(|(k, _)| *k).collect();
                return Err(Error::msg(format!(
                    "Unknown {field} \"{value}\" on token {n} ({written}). Use one of: {}.",
                    allowed.join(", ")
                )));
            }
        }
        let why = clean(&tok.reason);
        if !why.is_empty() {
            let Some(found) = reason(&why) else {
                return Err(Error::msg(format!(
                    "Unknown reason \"{why}\" on token {n} ({written}). Use one of: {}.",
                    REASONS.iter().map(|r| r.key).collect::<Vec<_>>().join(", ")
                )));
            };
            if let Some(case) = found.case {
                if !values[1].is_empty() && values[1] != case {
                    return Err(Error::msg(format!(
                        "Token {n} ({written}): the reason \"{why}\" calls for the {case}, but its case is {}.",
                        values[1]
                    )));
                }
            }
        }
        let word_id = match tok.word_id.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
            Some(id) => {
                let word = WordId::parse(id).map_err(|e| Error::msg(format!("Token {n} ({written}): {e}")))?;
                if crate::schema::words::table.find(word).count().get_result::<i64>(conn)? == 0 {
                    return Err(Error::msg(format!("Token {n} ({written}): no word {id}.")));
                }
                Some(word)
            }
            None => None,
        };
        let [pos, case, number, gender, person, tense, aspect, mood] = values;
        out.push(Token {
            position: crate::convert::count(i),
            form: written.clone(),
            lemma: tok.lemma.trim().to_string(),
            word_id,
            pos,
            case: case.clone(),
            number,
            gender,
            person,
            tense,
            aspect,
            mood,
            reason: why,
        });
    }
    Ok(out)
}

/// Keeps a sentence's tokens (replacing any it had). A token without a word
/// id is linked to the learner's word with its lemma, when there is one.
pub fn set_tokens(conn: &mut Conn, sentence_id: SentenceId, tokens: &[Token]) -> Result<()> {
    use crate::schema::sentence_tokens as st;
    diesel::delete(st::table.filter(st::sentence_id.eq(sentence_id))).execute(conn)?;
    let lemmas: Vec<String> = tokens.iter().filter(|t| t.word_id.is_none() && !t.lemma.is_empty()).map(|t| t.lemma.to_lowercase()).collect();
    let mut by_lemma: std::collections::HashMap<String, WordId> = std::collections::HashMap::new();
    if !lemmas.is_empty() {
        // The sentence's own lesson's words first, then any.
        let lesson: Option<LessonId> =
            crate::schema::sentences::table.find(sentence_id).select(crate::schema::sentences::lesson_id).first(conn).optional()?;
        let rows: Vec<(WordId, String, LessonId)> = crate::schema::words::table
            .select((crate::schema::words::id, crate::schema::words::pl, crate::schema::words::lesson_id))
            .load(conn)?;
        for (id, pl, word_lesson) in rows {
            let key = pl.to_lowercase();
            if lemmas.contains(&key) && (Some(word_lesson) == lesson || !by_lemma.contains_key(&key)) {
                by_lemma.insert(key, id);
            }
        }
    }
    for t in tokens {
        let word = t.word_id.or_else(|| by_lemma.get(&t.lemma.to_lowercase()).copied());
        diesel::insert_into(st::table)
            .values((
                st::sentence_id.eq(sentence_id),
                st::position.eq(t.position),
                st::form.eq(&t.form),
                st::lemma.eq(&t.lemma),
                st::word_id.eq(word),
                st::pos.eq(&t.pos),
                st::gram_case.eq(&t.case),
                st::number.eq(&t.number),
                st::gender.eq(&t.gender),
                st::person.eq(&t.person),
                st::tense.eq(&t.tense),
                st::aspect.eq(&t.aspect),
                st::mood.eq(&t.mood),
                st::reason.eq(&t.reason),
            ))
            .execute(conn)?;
    }
    Ok(())
}

/// A sentence's tokens, in order (none when it was never annotated).
pub fn tokens_of(conn: &mut Conn, sentence_id: SentenceId) -> Result<Vec<Token>> {
    use crate::schema::sentence_tokens as st;
    Ok(st::table.filter(st::sentence_id.eq(sentence_id)).order(st::position).select(Token::as_select()).load(conn)?)
}

/// One sentence the tutor annotates (`annotate_sentences`).
#[derive(Debug, Deserialize)]
pub struct AnnotateItem {
    pub id: String,
    pub tokens: Vec<TokenIn>,
}

/// Annotates existing sentences (the tutor, asked by the learner): each
/// checked against its own words; one bad one fails the call, saying which.
pub fn annotate(conn: &mut Conn, items: &[AnnotateItem]) -> Result<usize> {
    if items.len() > 60 {
        return Err(Error::msg("At most 60 sentences per call: annotate the rest in another call."));
    }
    for item in items {
        let id = SentenceId::parse(item.id.trim()).map_err(|e| Error::msg(e.to_string()))?;
        let pl: String = crate::schema::sentences::table
            .find(id)
            .select(crate::schema::sentences::pl)
            .first(conn)
            .optional()?
            .ok_or_else(|| Error::msg(format!("No sentence {}.", item.id)))?;
        let tokens = validate_tokens(conn, &pl, &item.tokens)?;
        set_tokens(conn, id, &tokens)?;
    }
    Ok(items.len())
}

/// Sentences in open courses with no tokens yet.
pub fn unannotated_count(conn: &mut Conn) -> Result<i64> {
    Ok(diesel::sql_query(
        "SELECT count(DISTINCT s.id) AS n FROM sentences s
           JOIN course_lessons cl ON cl.lesson_id = s.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM sentence_tokens t WHERE t.sentence_id = s.id)",
    )
    .get_result::<Count>(conn)?
    .n)
}

/// Unannotated sentences, a page of them, for the tutor: (id, Polish,
/// English, course).
pub fn unannotated(conn: &mut Conn, course_id: Option<CourseId>, limit: i64) -> Result<Vec<(String, String, String, String)>> {
    #[derive(QueryableByName)]
    struct Row {
        #[diesel(sql_type = diesel::sql_types::Text)]
        id: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        pl: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        en: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        course: String,
    }
    let course = course_id.map(|c| c.to_string()).unwrap_or_default();
    let rows: Vec<Row> = diesel::sql_query(
        "SELECT DISTINCT s.id AS id, s.pl AS pl, s.en AS en, c.title_en AS course FROM sentences s
           JOIN course_lessons cl ON cl.lesson_id = s.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM sentence_tokens t WHERE t.sentence_id = s.id) AND (?1 = '' OR c.id = ?1)
         ORDER BY course, id LIMIT ?2",
    )
    .bind::<diesel::sql_types::Text, _>(course)
    .bind::<diesel::sql_types::BigInt, _>(limit.clamp(1, 200))
    .load(conn)?;
    Ok(rows.into_iter().map(|r| (r.id, r.pl, r.en, r.course)).collect())
}

/// The token vocabulary as the tutor's tool schema describes it.
pub fn token_schema() -> serde_json::Value {
    let keys = |list: &[(&'static str, &'static str)]| list.iter().map(|(k, _)| *k).collect::<Vec<_>>();
    serde_json::json!({
        "type": "array",
        "description": "The sentence word by word: one token per word, in order, punctuation left out.",
        "items": {
            "type": "object",
            "properties": {
                "form": { "type": "string", "description": "The word as written in the sentence" },
                "lemma": { "type": "string", "description": "Its dictionary form" },
                "word_id": { "type": "string", "pattern": "^wd_[0-7][0-9a-hjkmnp-tv-z]{25}$", "description": "The learner's word it is, when known" },
                "pos": { "type": "string", "enum": keys(POS) },
                "case": { "type": "string", "enum": keys(CASES_LIST) },
                "number": { "type": "string", "enum": keys(NUMBERS_LIST) },
                "gender": { "type": "string", "enum": keys(GENDERS) },
                "person": { "type": "string", "enum": keys(PERSONS) },
                "tense": { "type": "string", "enum": keys(TENSES) },
                "aspect": { "type": "string", "enum": keys(ASPECTS) },
                "mood": { "type": "string", "enum": keys(MOODS) },
                "reason": { "type": "string", "enum": REASONS.iter().map(|r| r.key).collect::<Vec<_>>(), "description": "Why it has this form" }
            },
            "required": ["form", "lemma", "pos"]
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vocabulary_is_well_formed() {
        assert!(TAGS.len() >= 60, "{}", TAGS.len());
        let keys: std::collections::HashSet<_> = TAGS.iter().map(|t| t.key).collect();
        assert_eq!(keys.len(), TAGS.len(), "no two tags share a key");
        for t in TAGS {
            assert!(t.key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{}", t.key);
            assert!(!t.name.is_empty() && t.explain.len() > 10, "{}", t.key);
            assert_eq!(by_id(id_of(t.key)).map(|x| x.key), Some(t.key));
        }
        assert_eq!(id_of("prep-a"), id_of("prep-a"));
        assert!(id_of("prep-a").to_string().starts_with("gr_"));
    }

    #[test]
    fn unknown_tags_are_named_and_duplicates_dropped() {
        let ok = validate(&["Prep-A".into(), "elision".into(), "prep-a".into()]).unwrap();
        assert_eq!(ok.iter().map(|t| t.key).collect::<Vec<_>>(), ["prep-a", "elision"]);
        let err = validate(&["elision".into(), "ablative".into()]).unwrap_err().to_string();
        assert!(err.contains("ablative") && !err.contains("elision,"), "{err}");
    }

    #[test]
    fn reasons_and_values_are_well_formed() {
        let keys: std::collections::HashSet<_> = REASONS.iter().map(|r| r.key).collect();
        assert_eq!(keys.len(), REASONS.len());
        for r in REASONS {
            if let Some(case) = r.case {
                assert!(CASES_LIST.iter().any(|(k, _)| *k == case), "{}", r.key);
            }
        }
        // The preposition reasons are grammar tags too (the Structures page
        // links them).
        assert!(by_key("prep-a").is_some() && reason("prep-a").is_some());
        assert_eq!(words_of("Café, avec lait!").iter().map(|(w, _)| w.as_str()).collect::<Vec<_>>(), ["Café", "avec", "lait"]);
        assert_eq!(value_label("reason", "prep-a"), "à (to, at, in)");
    }
}
