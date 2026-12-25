#!/usr/bin/env node
import { createRequire } from "node:module";
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";
import { NOTE, QUIZ_ITEMS, SCALE, scoreQuiz } from "./index.js";

const { version } = createRequire(import.meta.url)("../package.json") as { version: string };

const server = new McpServer({ name: "attachment-style-quiz", version });

server.registerTool(
  "score_attachment_quiz",
  {
    title: "Attachment style quiz",
    description:
      "A 24-question attachment style quiz for self-reflection, not a diagnosis. Call it without answers to get the " +
      "questions and the 1-5 scale. Put the questions to the user, then call it again with their 24 answers in order " +
      "to get secure, anxious, avoidant or fearful-avoidant. Never fill in answers the user did not give.",
    inputSchema: {
      answers: z
        .array(z.number().int().min(1).max(5))
        .length(QUIZ_ITEMS.length)
        .optional()
        .describe("The user's 24 answers in question order, 1 = strongly disagree to 5 = strongly agree"),
    },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  async ({ answers }) => {
    const output = answers
      ? scoreQuiz(answers)
      : {
          scale: Object.fromEntries(SCALE.map((label, i) => [i + 1, label])),
          questions: QUIZ_ITEMS.map(({ id, text }) => ({ id, text })),
          note: NOTE,
        };
    return { content: [{ type: "text", text: JSON.stringify(output, null, 2) }] };
  },
);

await server.connect(new StdioServerTransport());
