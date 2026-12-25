import { expect, it } from "vitest";
import extension from "../src/pi.js";

const tools: any[] = [];
extension({ registerTool: (tool) => tools.push(tool) });
const [tool] = tools;

it("registers score_attachment_quiz", () => {
  expect(tools.map((t) => t.name)).toEqual(["score_attachment_quiz"]);
  expect(tool.description).toMatch(/not a diagnosis/);
});

it("hands out the questions when there are no answers", async () => {
  const quiz = JSON.parse((await tool.execute("1", {})).content[0].text);
  expect(quiz.questions).toHaveLength(24);
  expect(quiz.note).toMatch(/not a diagnosis/i);
});

// For "integer", pi cuts 2.5 to 2 before execute() runs; for "number" with multipleOf it rejects 2.5.
it("gives pi a schema that does not round answers", () => {
  const { items } = tool.parameters.properties.answers;
  expect(items).toMatchObject({ type: "number", multipleOf: 1, minimum: 1, maximum: 5 });
});

it("scores 24 answers and refuses 23", async () => {
  const answers = [4, 2, 2, 1, 5, 4, 4, 2, 3, 2, 2, 4, 5, 1, 4, 2, 3, 5, 4, 2, 4, 2, 2, 4];
  const result = JSON.parse((await tool.execute("1", { answers })).content[0].text);
  expect(result).toMatchObject({ style: "anxious", anxiety: 4, avoidance: 1.75 });
  expect(result.note).toMatch(/not a diagnosis/i);
  await expect(tool.execute("1", { answers: answers.slice(1) })).rejects.toThrow();
});
