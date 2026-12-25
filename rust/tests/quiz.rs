use std::collections::HashSet;

use attachment_style_quiz::{
    score_quiz, AttachmentStyle, Dimension, ScoreError, NOTE, QUIZ_ITEMS, SCALE,
};

const STYLES: [AttachmentStyle; 4] = [
    AttachmentStyle::Secure,
    AttachmentStyle::Anxious,
    AttachmentStyle::Avoidant,
    AttachmentStyle::FearfulAvoidant,
];

/// Answers that put each dimension at the given score on every item.
fn answers_for(anxiety: u8, avoidance: u8) -> Vec<u8> {
    QUIZ_ITEMS
        .iter()
        .map(|q| {
            let score = match q.dimension {
                Dimension::Anxiety => anxiety,
                Dimension::Avoidance => avoidance,
            };
            if q.reversed {
                6 - score
            } else {
                score
            }
        })
        .collect()
}

fn position(dimension: Dimension, reversed: bool) -> usize {
    QUIZ_ITEMS
        .iter()
        .position(|q| q.dimension == dimension && q.reversed == reversed)
        .unwrap()
}

#[test]
fn items_are_numbered_in_order_and_unique() {
    assert!(QUIZ_ITEMS.iter().map(|q| q.id).eq(1..=24));
    let texts: HashSet<_> = QUIZ_ITEMS.iter().map(|q| q.text).collect();
    assert_eq!(texts.len(), 24);
}

#[test]
fn each_dimension_has_12_items_with_4_reversed() {
    for dimension in [Dimension::Anxiety, Dimension::Avoidance] {
        let items = QUIZ_ITEMS.iter().filter(|q| q.dimension == dimension);
        assert_eq!(items.clone().count(), 12);
        assert_eq!(items.filter(|q| q.reversed).count(), 4);
    }
}

#[test]
fn extremes_give_the_four_styles() {
    for (style, anxiety, avoidance) in [
        (AttachmentStyle::Secure, 1, 1),
        (AttachmentStyle::Anxious, 5, 1),
        (AttachmentStyle::Avoidant, 1, 5),
        (AttachmentStyle::FearfulAvoidant, 5, 5),
    ] {
        let result = score_quiz(&answers_for(anxiety, avoidance)).unwrap();
        assert_eq!(result.style, style);
        assert_eq!(result.anxiety, f64::from(anxiety));
        assert_eq!(result.avoidance, f64::from(avoidance));
        assert_eq!(result.explanation, style.explanation());
        assert!(result.note.contains("not a diagnosis"));
    }
}

#[test]
fn the_midpoint_is_low_and_one_point_more_is_high() {
    let mut answers = answers_for(3, 3);
    assert_eq!(score_quiz(&answers).unwrap().style, AttachmentStyle::Secure);
    answers[position(Dimension::Anxiety, false)] = 4;
    let result = score_quiz(&answers).unwrap();
    assert_eq!(result.style, AttachmentStyle::Anxious);
    assert_eq!(result.anxiety, 3.08);
}

#[test]
fn agreeing_with_a_reversed_item_lowers_the_score() {
    let mut answers = answers_for(3, 3);
    answers[position(Dimension::Avoidance, true)] = 5;
    assert_eq!(score_quiz(&answers).unwrap().avoidance, 2.83);
}

#[test]
fn rejects_a_wrong_number_of_answers() {
    for count in [0, 23, 25] {
        assert_eq!(
            score_quiz(&vec![3; count]),
            Err(ScoreError::WrongCount(count))
        );
    }
}

#[test]
fn rejects_answers_off_the_scale() {
    let mut answers = [3; 24];
    answers[23] = 6;
    let last = ScoreError::OutOfRange { id: 24, answer: 6 };
    assert_eq!(score_quiz(&answers), Err(last));
    answers[0] = 0;
    let first = ScoreError::OutOfRange { id: 1, answer: 0 };
    assert_eq!(score_quiz(&answers), Err(first));
}

/// The remaining tests compare with the npm library (see fixtures/generate.mjs).
#[test]
fn items_match_the_npm_library() {
    let ours: String = QUIZ_ITEMS
        .iter()
        .map(|q| format!("{}\t{}\t{}\t{}\n", q.id, q.dimension, q.reversed, q.text))
        .collect();
    assert_eq!(ours, include_str!("fixtures/items.tsv"));
}

#[test]
fn texts_match_the_npm_library() {
    let mut seen = 0;
    for line in include_str!("fixtures/texts.tsv").lines() {
        let (key, text) = line.split_once('\t').unwrap();
        match key {
            "scale" => assert_eq!(SCALE.join("|"), text),
            "note" => assert_eq!(NOTE, text),
            _ => {
                let style = STYLES.iter().find(|s| s.as_str() == key).unwrap();
                assert_eq!(style.explanation(), text);
            }
        }
        seen += 1;
    }
    assert_eq!(seen, 6);
}

#[test]
fn scores_match_the_npm_library() {
    let mut cases = 0;
    for line in include_str!("fixtures/scores.tsv").lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [answers, style, anxiety, avoidance] = fields[..] else {
            panic!("bad fixture line: {line}");
        };
        let answers: Vec<u8> = answers.bytes().map(|b| b - b'0').collect();
        let result = score_quiz(&answers).unwrap();
        assert_eq!(result.style.as_str(), style, "{line}");
        assert_eq!(result.anxiety, anxiety.parse::<f64>().unwrap(), "{line}");
        assert_eq!(
            result.avoidance,
            avoidance.parse::<f64>().unwrap(),
            "{line}"
        );
        cases += 1;
    }
    assert_eq!(cases, 397);
}
