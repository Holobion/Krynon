use std::fmt;
use std::ops::RangeInclusive;

use crate::model::{NewCategoryInput, NewProductInput, NewProductTypeInput, TranslationEntry};

/// Keeps the identifier derived from the name within the 255 characters of the `id` columns.
const MAX_NAME_LENGTH: usize = 100;
const MAX_DESCRIPTION_LENGTH: usize = 2_000;
const MAX_EMOJI_LENGTH: usize = 16;
const MAX_UNIT_LENGTH: usize = 30;
const MAX_LOCALE_LENGTH: usize = 35;
const MAX_ID_LENGTH: usize = 255;

const MAX_TRANSLATIONS: usize = 20;
const MAX_CATEGORIES: usize = 50;
const MAX_SCORES: usize = 100;

const SCORE_RANGE: RangeInclusive<f64> = 0.0..=10.0;
const PRICE_RANGE: RangeInclusive<f64> = 0.0..=1_000_000_000.0;
const MAX_QUANTITY: f64 = 1_000_000_000.0;

/// Reason why the input of a creation request is refused.
#[derive(Debug, Clone, PartialEq)]
pub enum InvalidInput {
    /// A required text is empty.
    Empty { field: &'static str },
    /// A text has more characters than allowed.
    TooLong { field: &'static str, maximum: usize },
    /// A text contains control characters.
    ControlCharacter { field: &'static str },
    /// A list has more entries than allowed.
    TooManyEntries { field: &'static str, maximum: usize },
    /// A number is not finite or is outside its range.
    OutOfRange {
        field: &'static str,
        minimum: f64,
        maximum: f64,
    },
    /// The quantity is not finite, not positive or too large.
    InvalidQuantity,
}

impl fmt::Display for InvalidInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty { field } => write!(formatter, "{field} must not be empty"),
            Self::TooLong { field, maximum } => {
                write!(formatter, "{field} must not exceed {maximum} characters")
            }
            Self::ControlCharacter { field } => {
                write!(formatter, "{field} must not contain control characters")
            }
            Self::TooManyEntries { field, maximum } => {
                write!(formatter, "{field} must not exceed {maximum} entries")
            }
            Self::OutOfRange {
                field,
                minimum,
                maximum,
            } => write!(formatter, "{field} must be between {minimum} and {maximum}"),
            Self::InvalidQuantity => write!(
                formatter,
                "quantity must be greater than 0 and at most {MAX_QUANTITY}"
            ),
        }
    }
}

impl std::error::Error for InvalidInput {}

impl NewCategoryInput {
    /// Checks the size of every field.
    ///
    /// # Errors
    ///
    /// Returns the first [`InvalidInput`] found.
    pub fn validate(&self) -> Result<(), InvalidInput> {
        validate_emoji(&self.emoji)?;
        validate_translations(&self.translations)
    }
}

impl NewProductTypeInput {
    /// Checks the size of every field.
    ///
    /// # Errors
    ///
    /// Returns the first [`InvalidInput`] found.
    pub fn validate(&self) -> Result<(), InvalidInput> {
        validate_emoji(&self.emoji)?;
        validate_translations(&self.translations)?;
        validate_entry_count("categories", self.category_ids.len(), MAX_CATEGORIES)?;
        self.category_ids
            .iter()
            .try_for_each(|id| validate_required_line("category id", id, MAX_ID_LENGTH))
    }
}

impl NewProductInput {
    /// Checks the size of every text and list, and the range of every number.
    ///
    /// # Errors
    ///
    /// Returns the first [`InvalidInput`] found.
    pub fn validate(&self) -> Result<(), InvalidInput> {
        validate_required_line("product type id", &self.product_type_id, MAX_ID_LENGTH)?;
        validate_translations(&self.translations)?;
        validate_range("price", self.price, PRICE_RANGE)?;
        self.quantity.map_or(Ok(()), validate_quantity)?;
        self.unit
            .as_deref()
            .map_or(Ok(()), |unit| validate_line("unit", unit, MAX_UNIT_LENGTH))?;
        validate_entry_count("scores", self.scores.len(), MAX_SCORES)?;
        self.scores.iter().try_for_each(|(criterion_id, score)| {
            validate_required_line("criterion id", criterion_id, MAX_ID_LENGTH)?;
            validate_range("score", *score, SCORE_RANGE)
        })
    }
}

fn validate_translations(entries: &[TranslationEntry]) -> Result<(), InvalidInput> {
    validate_entry_count("translations", entries.len(), MAX_TRANSLATIONS)?;
    entries.iter().try_for_each(|entry| {
        validate_line("locale", &entry.locale, MAX_LOCALE_LENGTH)?;
        validate_line("name", &entry.name, MAX_NAME_LENGTH)?;
        entry
            .description
            .as_deref()
            .map_or(Ok(()), validate_description)
    })
}

fn validate_emoji(emoji: &str) -> Result<(), InvalidInput> {
    validate_required_line("emoji", emoji, MAX_EMOJI_LENGTH)
}

fn validate_description(description: &str) -> Result<(), InvalidInput> {
    let field = "description";
    validate_length(field, description, MAX_DESCRIPTION_LENGTH)?;
    let is_forbidden = |c: char| c.is_control() && !matches!(c, '\n' | '\r' | '\t');
    if description.contains(is_forbidden) {
        return Err(InvalidInput::ControlCharacter { field });
    }
    Ok(())
}

fn validate_required_line(
    field: &'static str,
    value: &str,
    maximum: usize,
) -> Result<(), InvalidInput> {
    if value.trim().is_empty() {
        return Err(InvalidInput::Empty { field });
    }
    validate_line(field, value, maximum)
}

fn validate_line(field: &'static str, value: &str, maximum: usize) -> Result<(), InvalidInput> {
    validate_length(field, value, maximum)?;
    if value.contains(char::is_control) {
        return Err(InvalidInput::ControlCharacter { field });
    }
    Ok(())
}

fn validate_length(field: &'static str, value: &str, maximum: usize) -> Result<(), InvalidInput> {
    if value.chars().count() > maximum {
        return Err(InvalidInput::TooLong { field, maximum });
    }
    Ok(())
}

fn validate_entry_count(
    field: &'static str,
    count: usize,
    maximum: usize,
) -> Result<(), InvalidInput> {
    if count > maximum {
        return Err(InvalidInput::TooManyEntries { field, maximum });
    }
    Ok(())
}

fn validate_range(
    field: &'static str,
    value: f64,
    range: RangeInclusive<f64>,
) -> Result<(), InvalidInput> {
    if !range.contains(&value) {
        return Err(InvalidInput::OutOfRange {
            field,
            minimum: *range.start(),
            maximum: *range.end(),
        });
    }
    Ok(())
}

fn validate_quantity(quantity: f64) -> Result<(), InvalidInput> {
    if quantity > 0.0 && quantity <= MAX_QUANTITY {
        Ok(())
    } else {
        Err(InvalidInput::InvalidQuantity)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    fn translation(name: &str) -> TranslationEntry {
        TranslationEntry {
            locale: "en".to_string(),
            name: name.to_string(),
            description: Some("First line\nSecond line".to_string()),
        }
    }

    fn category() -> NewCategoryInput {
        NewCategoryInput {
            emoji: "👩‍👩‍👧‍👦".to_string(),
            translations: vec![translation("Books")],
        }
    }

    fn product_type() -> NewProductTypeInput {
        NewProductTypeInput {
            emoji: "📚".to_string(),
            translations: vec![translation("Novels")],
            category_ids: vec!["books".to_string()],
        }
    }

    fn product() -> NewProductInput {
        NewProductInput {
            product_type_id: "novels".to_string(),
            price: 12.5,
            quantity: Some(1.0),
            unit: Some("piece".to_string()),
            translations: vec![translation("Dune")],
            scores: HashMap::from([("durability".to_string(), 7.0)]),
        }
    }

    #[test]
    fn accepts_valid_inputs() {
        assert_eq!(category().validate(), Ok(()));
        assert_eq!(product_type().validate(), Ok(()));
        assert_eq!(product().validate(), Ok(()));
    }

    #[test]
    fn limits_the_length_of_names_in_characters() {
        let mut input = category();
        input.translations = vec![translation(&"é".repeat(MAX_NAME_LENGTH))];
        assert_eq!(input.validate(), Ok(()));

        input.translations = vec![translation(&"é".repeat(MAX_NAME_LENGTH + 1))];
        assert_eq!(
            input.validate(),
            Err(InvalidInput::TooLong {
                field: "name",
                maximum: MAX_NAME_LENGTH
            })
        );
    }

    #[test]
    fn limits_the_length_of_descriptions() {
        let mut input = category();
        input.translations[0].description = Some("a".repeat(MAX_DESCRIPTION_LENGTH + 1));

        assert_eq!(
            input.validate(),
            Err(InvalidInput::TooLong {
                field: "description",
                maximum: MAX_DESCRIPTION_LENGTH
            })
        );
    }

    #[test]
    fn rejects_control_characters() {
        let mut input = category();
        input.translations = vec![translation("Bo\0oks")];
        assert_eq!(
            input.validate(),
            Err(InvalidInput::ControlCharacter { field: "name" })
        );

        let mut input = category();
        input.translations[0].description = Some("nul \0".to_string());
        assert_eq!(
            input.validate(),
            Err(InvalidInput::ControlCharacter {
                field: "description"
            })
        );
    }

    #[test]
    fn rejects_an_empty_emoji() {
        let mut input = category();
        input.emoji = " ".to_string();

        assert_eq!(
            input.validate(),
            Err(InvalidInput::Empty { field: "emoji" })
        );
    }

    #[test]
    fn limits_the_number_of_entries() {
        let mut too_many_translations = category();
        too_many_translations.translations = vec![translation("Books"); MAX_TRANSLATIONS + 1];
        assert_eq!(
            too_many_translations.validate(),
            Err(InvalidInput::TooManyEntries {
                field: "translations",
                maximum: MAX_TRANSLATIONS
            })
        );

        let mut too_many_categories = product_type();
        too_many_categories.category_ids = vec!["books".to_string(); MAX_CATEGORIES + 1];
        assert_eq!(
            too_many_categories.validate(),
            Err(InvalidInput::TooManyEntries {
                field: "categories",
                maximum: MAX_CATEGORIES
            })
        );

        let mut too_many_scores = product();
        too_many_scores.scores = (0..=MAX_SCORES)
            .map(|index| (format!("criterion-{index}"), 5.0))
            .collect();
        assert_eq!(
            too_many_scores.validate(),
            Err(InvalidInput::TooManyEntries {
                field: "scores",
                maximum: MAX_SCORES
            })
        );
    }

    #[test]
    fn scores_stay_between_0_and_10() {
        for (score, is_valid) in [
            (0.0, true),
            (10.0, true),
            (-0.1, false),
            (10.1, false),
            (f64::NAN, false),
            (f64::INFINITY, false),
        ] {
            let mut input = product();
            input.scores.insert("durability".to_string(), score);
            assert_eq!(input.validate().is_ok(), is_valid, "score {score}");
        }
    }

    #[test]
    fn prices_are_finite_and_not_negative() {
        for (price, is_valid) in [
            (0.0, true),
            (1_000_000_000.0, true),
            (-0.01, false),
            (1_000_000_000.1, false),
            (f64::NAN, false),
        ] {
            let mut input = product();
            input.price = price;
            assert_eq!(input.validate().is_ok(), is_valid, "price {price}");
        }
    }

    #[test]
    fn quantities_are_optional_but_positive() {
        for (quantity, is_valid) in [
            (None, true),
            (Some(0.5), true),
            (Some(0.0), false),
            (Some(-1.0), false),
            (Some(f64::INFINITY), false),
        ] {
            let mut input = product();
            input.quantity = quantity;
            assert_eq!(input.validate().is_ok(), is_valid, "quantity {quantity:?}");
        }
    }
}
