import { describe, expect, it } from "vitest";
import { QUIZ_ITEMS, SCALE, scoreQuiz, type Dimension } from "../src/index.js";

/** Answers that put each dimension at the given score on every item. */
const answersFor = (scores: Record<Dimension, number>) =>
  QUIZ_ITEMS.map((q) => (q.reversed ? 6 - scores[q.dimension] : scores[q.dimension]));

describe("QUIZ_ITEMS", () => {
  it("has 24 unique items numbered in order", () => {
    expect(QUIZ_ITEMS.map((q) => q.id)).toEqual(Array.from({ length: 24 }, (_, i) => i + 1));
    expect(new Set(QUIZ_ITEMS.map((q) => q.text)).size).toBe(24);
  });

  it.each(["anxiety", "avoidance"] as const)("has 12 %s items, 4 of them reversed", (dimension) => {
    const items = QUIZ_ITEMS.filter((q) => q.dimension === dimension);
    expect(items).toHaveLength(12);
    expect(items.filter((q) => q.reversed)).toHaveLength(4);
  });

  it("has a five-step scale", () => {
    expect(SCALE).toHaveLength(5);
  });
});

describe("scoreQuiz", () => {
  it.each([
    ["secure", 1, 1],
    ["anxious", 5, 1],
    ["avoidant", 1, 5],
    ["fearful-avoidant", 5, 5],
  ] as const)("returns %s for anxiety %i and avoidance %i", (style, anxiety, avoidance) => {
    const result = scoreQuiz(answersFor({ anxiety, avoidance }));
    expect(result).toMatchObject({ style, anxiety, avoidance });
    expect(result.explanation.length).toBeGreaterThan(40);
    expect(result.note).toMatch(/not a diagnosis/i);
  });

  it("scores a fixed answer sheet (the README example)", () => {
    const answers = [4, 2, 2, 1, 5, 4, 4, 2, 3, 2, 2, 4, 5, 1, 4, 2, 3, 5, 4, 2, 4, 2, 2, 4];
    expect(scoreQuiz(answers)).toMatchObject({ style: "anxious", anxiety: 4, avoidance: 1.75 });
  });

  it("treats the exact midpoint as low and one point above it as high", () => {
    const answers = answersFor({ anxiety: 3, avoidance: 3 });
    expect(scoreQuiz(answers)).toMatchObject({ style: "secure", anxiety: 3, avoidance: 3 });
    answers[QUIZ_ITEMS.findIndex((q) => q.dimension === "anxiety" && !q.reversed)] = 4;
    expect(scoreQuiz(answers)).toMatchObject({ style: "anxious", anxiety: 3.08 });
  });

  it("lowers the score when a reversed item is agreed with", () => {
    const answers = answersFor({ anxiety: 3, avoidance: 3 });
    answers[QUIZ_ITEMS.findIndex((q) => q.dimension === "avoidance" && q.reversed)] = 5;
    expect(scoreQuiz(answers).avoidance).toBe(2.83);
  });

  it.each([
    ["too few answers", Array(23).fill(3)],
    ["too many answers", Array(25).fill(3)],
    ["zero", [0, ...Array(23).fill(3)]],
    ["six", [...Array(23).fill(3), 6]],
    ["a fraction", [2.5, ...Array(23).fill(3)]],
    ["NaN", [NaN, ...Array(23).fill(3)]],
    ["a numeric string", ["3", ...Array(23).fill(3)]],
    ["a sparse list", Array(24)],
    ["no list", undefined],
  ])("rejects %s", (_name, bad) => {
    expect(() => scoreQuiz(bad as number[])).toThrow();
  });
});
