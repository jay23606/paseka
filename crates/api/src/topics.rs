//! The topic an attribute of a person's card stands under on the owner's page (ADR-0130 section
//! 4): by its fact's domain, else by the words of its name.

use serde_json::{Value, json};

/// The topic of who the person is: name, birth, home, work and family.
const MAIN: &str = "main";

/// The topic of an attribute that neither table knows.
const OTHER: &str = "other";

/// The topic of each starting domain of the garden.
const DOMAINS: [(&str, &str); 20] = [
    ("food", "tastes"),
    ("restaurants", "tastes"),
    ("health", "health"),
    ("doctors", "health"),
    ("medicines", "health"),
    ("allergies", "health"),
    ("hobbies", "tastes"),
    ("theatre", "tastes"),
    ("travel", "tastes"),
    ("documents", "documents"),
    ("finance", "money"),
    ("housing", MAIN),
    ("transport", OTHER),
    ("work", MAIN),
    ("family", MAIN),
    ("friends", MAIN),
    ("sports", "tastes"),
    ("shopping", "tastes"),
    ("pets", MAIN),
    ("education", MAIN),
];

/// The words of each topic; the first topic with a word of the name wins, so `doctor_name` is
/// `health` and `tax_id` is `documents`.
const WORDS: [(&str, &[&str]); 5] = [
    (
        "documents",
        &[
            "passport",
            "visa",
            "id",
            "identity",
            "document",
            "documents",
            "license",
            "licence",
            "certificate",
            "permit",
            "insurance",
            "policy",
            "snils",
            "inn",
        ],
    ),
    (
        "health",
        &[
            "health",
            "blood",
            "allergy",
            "allergies",
            "diagnosis",
            "disease",
            "illness",
            "condition",
            "medicine",
            "medicines",
            "medication",
            "medications",
            "doctor",
            "dentist",
            "clinic",
            "vaccine",
            "vaccination",
            "height",
            "weight",
            "vision",
        ],
    ),
    (
        "money",
        &[
            "money", "bank", "iban", "salary", "income", "budget", "rent", "mortgage", "loan",
            "debt", "credit", "tax", "currency", "savings", "pension", "payment",
        ],
    ),
    (
        "tastes",
        &[
            "favorite",
            "favourite",
            "preference",
            "preferences",
            "taste",
            "tastes",
            "hobby",
            "hobbies",
            "interest",
            "interests",
            "diet",
            "food",
            "drink",
            "dish",
            "cuisine",
            "restaurant",
            "music",
            "film",
            "movie",
            "book",
            "sport",
            "size",
        ],
    ),
    (
        MAIN,
        &[
            "name",
            "surname",
            "nickname",
            "birth",
            "birthday",
            "birthdate",
            "birthplace",
            "born",
            "age",
            "gender",
            "origin",
            "nationality",
            "citizenship",
            "language",
            "languages",
            "native",
            "city",
            "town",
            "country",
            "address",
            "home",
            "residence",
            "location",
            "timezone",
            "phone",
            "email",
            "telegram",
            "job",
            "employer",
            "company",
            "workplace",
            "work",
            "position",
            "role",
            "title",
            "occupation",
            "profession",
            "education",
            "degree",
            "diploma",
            "school",
            "university",
            "relation",
            "relationship",
            "marital",
            "family",
            "spouse",
            "wife",
            "husband",
            "partner",
            "child",
            "children",
            "son",
            "daughter",
            "mother",
            "father",
            "parents",
            "sister",
            "brother",
        ],
    ),
];

/// Gives each of the attributes of `card`, a C7 `PersonResponse`, its `topic`.
pub fn mark(card: &mut Value) {
    let attributes = card.get_mut("attributes").and_then(Value::as_array_mut);
    for item in attributes.into_iter().flatten() {
        let Some(name) = item["attribute"].as_str() else {
            continue;
        };
        let topic = topic(name, item["fact"]["domain"].as_str());
        item["topic"] = json!(topic);
    }
}

/// The topic of the attribute `name` whose fact is of `domain`; a domain outside [`DOMAINS`] says
/// nothing, and a word of the name, a run of letters and digits in any case, counts only whole.
fn topic(name: &str, domain: Option<&str>) -> &'static str {
    let by_domain = DOMAINS
        .iter()
        .find(|(slug, _)| domain == Some(*slug))
        .map(|(_, topic)| *topic);
    let has = |words: &[&str]| {
        name.split(|c: char| !c.is_alphanumeric())
            .any(|word| words.iter().any(|known| word.eq_ignore_ascii_case(known)))
    };
    let by_words = || {
        WORDS
            .iter()
            .find(|(_, words)| has(words))
            .map(|(topic, _)| *topic)
    };
    by_domain.or_else(by_words).unwrap_or(OTHER)
}
