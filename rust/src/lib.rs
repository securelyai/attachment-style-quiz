//! A 24-statement attachment style quiz and its scorer.
//!
//! Show the [`QUIZ_ITEMS`] to a reader, collect one answer per item on the
//! five-step [`SCALE`], and pass the answers to [`score_quiz`]. The result has a
//! mean for anxiety, a mean for avoidance and the style they point to.
//!
//! This is **not a diagnosis**. The statements are original, do not come from a
//! published scale and have not been validated. Every result carries that
//! reminder in [`QuizResult::note`]; please show it.
//!
//! ```
//! use attachment_style_quiz::{score_quiz, AttachmentStyle};
//!
//! // Someone who neither agrees nor disagrees with anything.
//! let answers = [3; 24];
//! let result = score_quiz(&answers)?;
//!
//! assert_eq!(result.style, AttachmentStyle::Secure);
//! assert_eq!((result.anxiety, result.avoidance), (3.0, 3.0));
//! # Ok::<(), attachment_style_quiz::ScoreError>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;

mod items;

pub use items::QUIZ_ITEMS;

/// Labels for answers 1 to 5, in order.
pub const SCALE: [&str; 5] = [
    "strongly disagree",
    "disagree",
    "neither agree nor disagree",
    "agree",
    "strongly agree",
];

/// The reminder attached to every result.
pub const NOTE: &str = "This is not a diagnosis. It is a self-reflection quiz with our own \
    unvalidated questions, and the result can change with time, mood and relationship.";

/// What an item measures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dimension {
    /// Worry about losing closeness.
    Anxiety,
    /// Discomfort with closeness.
    Avoidance,
}

impl Dimension {
    /// The lowercase name: `"anxiety"` or `"avoidance"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Anxiety => "anxiety",
            Self::Avoidance => "avoidance",
        }
    }
}

impl fmt::Display for Dimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// One statement of the quiz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QuizItem {
    /// Position in the quiz, 1 to 24.
    pub id: u8,
    /// The statement to agree or disagree with.
    pub text: &'static str,
    /// The score this item counts towards.
    pub dimension: Dimension,
    /// True if agreeing lowers the score.
    pub reversed: bool,
}

/// The four possible outcomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttachmentStyle {
    /// Low anxiety, low avoidance.
    Secure,
    /// High anxiety, low avoidance.
    Anxious,
    /// Low anxiety, high avoidance.
    Avoidant,
    /// High anxiety, high avoidance.
    FearfulAvoidant,
}

impl AttachmentStyle {
    /// The lowercase name, for example `"fearful-avoidant"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Secure => "secure",
            Self::Anxious => "anxious",
            Self::Avoidant => "avoidant",
            Self::FearfulAvoidant => "fearful-avoidant",
        }
    }

    /// Two sentences describing the style, addressed to the person who answered.
    pub const fn explanation(self) -> &'static str {
        match self {
            Self::Secure => {
                "Your answers lean towards feeling at ease with closeness and fairly sure of the \
                people you love. Distance or disagreement probably does not shake that for long."
            }
            Self::Anxious => {
                "Your answers lean towards welcoming closeness while worrying about losing it. \
                Silence or small changes may feel bigger to you than they were meant to be."
            }
            Self::Avoidant => {
                "Your answers lean towards protecting your independence and handling feelings \
                alone. You may not worry much about being left, but a lot of closeness can feel \
                like pressure."
            }
            Self::FearfulAvoidant => {
                "Your answers lean both ways: worrying about losing people and pulling back when \
                they come close. Wanting connection and guarding against it at the same time can \
                be tiring."
            }
        }
    }
}

impl fmt::Display for AttachmentStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// A scored quiz.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QuizResult {
    /// The style the two scores point to.
    pub style: AttachmentStyle,
    /// Mean anxiety score, 1 (low) to 5 (high), rounded to 2 decimals.
    pub anxiety: f64,
    /// Mean avoidance score, 1 (low) to 5 (high), rounded to 2 decimals.
    pub avoidance: f64,
    /// Same text as [`AttachmentStyle::explanation`].
    pub explanation: &'static str,
    /// Always [`NOTE`], the "not a diagnosis" reminder.
    pub note: &'static str,
}

/// Why a set of answers could not be scored.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScoreError {
    /// There must be exactly one answer per item; this is how many there were.
    WrongCount(usize),
    /// An answer is outside 1 to 5.
    OutOfRange {
        /// The [`QuizItem::id`] of the item.
        id: u8,
        /// The rejected answer.
        answer: u8,
    },
}

impl fmt::Display for ScoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongCount(got) => {
                write!(f, "expected {} answers, got {got}", QUIZ_ITEMS.len())
            }
            Self::OutOfRange { id, answer } => {
                write!(f, "answer {id} must be from 1 to 5, got {answer}")
            }
        }
    }
}

impl std::error::Error for ScoreError {}

/// Scores a completed quiz.
///
/// `answers` holds 24 numbers from 1 (strongly disagree) to 5 (strongly agree),
/// in the order of [`QUIZ_ITEMS`]. Answers to reversed items are flipped, then
/// each dimension is averaged. A mean above 3 counts as high; exactly 3 does not.
///
/// # Errors
///
/// [`ScoreError::WrongCount`] unless there are 24 answers, and
/// [`ScoreError::OutOfRange`] for the first answer that is not 1 to 5.
///
/// # Examples
///
/// ```
/// use attachment_style_quiz::{score_quiz, ScoreError};
///
/// let mut answers = [2; 24];
/// assert!(score_quiz(&answers).is_ok());
///
/// answers[6] = 9;
/// assert_eq!(score_quiz(&answers), Err(ScoreError::OutOfRange { id: 7, answer: 9 }));
/// ```
pub fn score_quiz(answers: &[u8]) -> Result<QuizResult, ScoreError> {
    if answers.len() != QUIZ_ITEMS.len() {
        return Err(ScoreError::WrongCount(answers.len()));
    }

    let (mut anxiety, mut avoidance) = (0, 0);
    for (item, &answer) in QUIZ_ITEMS.iter().zip(answers) {
        if !(1..=5).contains(&answer) {
            return Err(ScoreError::OutOfRange {
                id: item.id,
                answer,
            });
        }
        let points = u32::from(if item.reversed { 6 - answer } else { answer });
        match item.dimension {
            Dimension::Anxiety => anxiety += points,
            Dimension::Avoidance => avoidance += points,
        }
    }

    let per_dimension = (QUIZ_ITEMS.len() / 2) as f64;
    let anxiety = f64::from(anxiety) / per_dimension;
    let avoidance = f64::from(avoidance) / per_dimension;
    let style = match (anxiety > 3.0, avoidance > 3.0) {
        (false, false) => AttachmentStyle::Secure,
        (true, false) => AttachmentStyle::Anxious,
        (false, true) => AttachmentStyle::Avoidant,
        (true, true) => AttachmentStyle::FearfulAvoidant,
    };

    Ok(QuizResult {
        style,
        anxiety: (anxiety * 100.0).round() / 100.0,
        avoidance: (avoidance * 100.0).round() / 100.0,
        explanation: style.explanation(),
        note: NOTE,
    })
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
