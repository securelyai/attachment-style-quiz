# attachment-style-quiz

Everything you need to put an attachment style quiz in a Rust program: 24 statements, a five-point agreement scale, and a scoring function that names one of four styles (secure, anxious, avoidant, fearful-avoidant). There are no dependencies.

**A result is not a diagnosis.** The statements are our own writing, not a clinical or published instrument, and nobody has validated them. They are meant to start some honest thinking. The same reminder is included in every result as `note`, so you can print it beside the score.

## Install

```sh
cargo add attachment-style-quiz
```

## Asking and scoring

```rust
use attachment_style_quiz::{score_quiz, AttachmentStyle, QUIZ_ITEMS, SCALE};

// Show the statements however you like.
for item in &QUIZ_ITEMS {
    println!("{}. {}", item.id, item.text);
}
println!("1 = {}, 5 = {}", SCALE[0], SCALE[4]);

// Collect 24 answers in the same order. These are made up.
let answers = [
    1, 5, 4, 4, 2, 2, 1, 4, 2, 5, 4, 1, //
    2, 4, 1, 3, 5, 2, 2, 4, 1, 5, 4, 2,
];

let result = score_quiz(&answers).expect("24 answers from 1 to 5");
assert_eq!(result.style, AttachmentStyle::Avoidant);
assert_eq!(result.anxiety, 1.58);
assert_eq!(result.avoidance, 4.25);

println!("{}\n{}\n{}", result.style, result.explanation, result.note);
```

## What the numbers mean

The statements split evenly between two themes. *Anxiety* is the fear that closeness will go away; *avoidance* is unease when closeness arrives. Each theme gets the mean of its 12 answers, from 1 to 5, after flipping the four statements that are phrased in the opposite direction.

- Neither mean above 3: secure
- Only anxiety above 3: anxious
- Only avoidance above 3: avoidant
- Both above 3: fearful-avoidant

The cut-off is sharp, but people are not. If a mean lands close to 3, display it along with the label.

`score_quiz` returns a `ScoreError` if the number of answers is wrong or one of them falls outside 1 to 5.

## Relation to the TypeScript package

The quiz is also [published on npm](https://www.npmjs.com/package/attachment-style-quiz) for TypeScript and JavaScript. Statements, texts and scores are identical, which the test suite confirms against recorded output. The MCP server for AI assistants exists only on the TypeScript side.

## Who makes this

We are the team that builds [Securely](https://securelyai.app/). The code and the statements are MIT licensed.
