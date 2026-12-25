import { z } from "zod";
import { NOTE, QUIZ_ITEMS, SCALE, scoreQuiz } from "./index.js";

/** The one part of pi's ExtensionAPI used here; typed locally so the package does not have to depend on pi. */
interface Pi {
  registerTool(tool: object): void;
}

const parameters = z.object({
  answers: z
    .array(z.number().multipleOf(1).min(1).max(5)) // not int(): pi rounds "integer" arguments down
    .length(QUIZ_ITEMS.length)
    .optional()
    .describe("The user's 24 answers in question order, 1 = strongly disagree to 5 = strongly agree"),
});

/** pi extension: registers score_attachment_quiz, the same tool the MCP server offers. */
export default function (pi: Pi): void {
  pi.registerTool({
    name: "score_attachment_quiz",
    label: "Attachment style quiz",
    description:
      "A 24-question attachment style quiz for self-reflection, not a diagnosis. Call it without answers to get the " +
      "questions and the 1-5 scale. Put the questions to the user, then call it again with their 24 answers in order " +
      "to get secure, anxious, avoidant or fearful-avoidant. Never fill in answers the user did not give.",
    parameters: z.toJSONSchema(parameters, { io: "input" }),
    annotations: { readOnlyHint: true, openWorldHint: false },
    async execute(_toolCallId: string, params: unknown) {
      const { answers } = parameters.parse(params);
      const result = answers
        ? scoreQuiz(answers)
        : {
            scale: Object.fromEntries(SCALE.map((label, i) => [i + 1, label])),
            questions: QUIZ_ITEMS.map(({ id, text }) => ({ id, text })),
            note: NOTE,
          };
      return { content: [{ type: "text", text: JSON.stringify(result, null, 2) }], details: result };
    },
  });
}
