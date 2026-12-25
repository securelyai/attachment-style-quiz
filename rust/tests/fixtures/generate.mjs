// Records the quiz texts and scored answer sheets from the built npm library, for tests/quiz.rs.
// From the repo root: npm run build && node rust/tests/fixtures/generate.mjs
import { writeFileSync } from "node:fs";
import { NOTE, QUIZ_ITEMS, SCALE, scoreQuiz } from "../../../dist/index.js";

const save = (name, rows) =>
  writeFileSync(new URL(name, import.meta.url), rows.map((r) => r.join("\t") + "\n").join(""));

let state = 1;
const below = (n) => {
  state = (state * 48271) % 2147483647;
  return state % n;
};

const sheets = [];
// Every possible total of both dimensions: raise one item at a time from all-lowest to all-highest.
const sheet = QUIZ_ITEMS.map((q) => (q.reversed ? 5 : 1));
sheets.push([...sheet]);
for (let step = 0; step < 4; step++) {
  QUIZ_ITEMS.forEach((q, i) => {
    sheet[i] += q.reversed ? -1 : 1;
    sheets.push([...sheet]);
  });
}
// Random sheets, each leaning a different way.
for (let i = 0; i < 300; i++) {
  const lean = { anxiety: below(5), avoidance: below(5) };
  sheets.push(
    QUIZ_ITEMS.map((q) => {
      const score = 1 + (below(3) === 0 ? below(5) : lean[q.dimension]);
      return q.reversed ? 6 - score : score;
    }),
  );
}

const explanations = new Map();
save(
  "scores.tsv",
  sheets.map((answers) => {
    const r = scoreQuiz(answers);
    explanations.set(r.style, r.explanation);
    return [answers.join(""), r.style, r.anxiety, r.avoidance];
  }),
);
save("items.tsv", QUIZ_ITEMS.map((q) => [q.id, q.dimension, q.reversed, q.text]));
save("texts.tsv", [["scale", SCALE.join("|")], ["note", NOTE], ...explanations]);
