# attachment-style-quiz

Twenty-four short statements about how you act when someone matters to you, plus a function that turns the answers into one of four attachment styles: secure, anxious, avoidant or fearful-avoidant.

Use it to add a quiz to your own app, or connect it to an AI assistant through MCP and take the quiz in a chat.

> **Not a diagnosis.** We wrote the statements ourselves. They are not taken from a published psychology scale and have not been clinically validated. Treat a result as something to think about, not as a verdict on you or anyone else.

## Getting started

```sh
npm install attachment-style-quiz
```

Node 18+ and ES modules.

```ts
import { QUIZ_ITEMS, SCALE, scoreQuiz } from "attachment-style-quiz";

QUIZ_ITEMS.length; // 24
QUIZ_ITEMS[0].text; // "When a reply takes longer than usual, my mind starts writing sad endings."
SCALE; // ["strongly disagree", "disagree", "neither agree nor disagree", "agree", "strongly agree"]

// One answer per item, in order, from 1 (strongly disagree) to 5 (strongly agree)
const result = scoreQuiz([4, 2, 2, 1, 5, 4, 4, 2, 3, 2, 2, 4, 5, 1, 4, 2, 3, 5, 4, 2, 4, 2, 2, 4]);

result.style; // "anxious"
result.anxiety; // 4
result.avoidance; // 1.75
result.explanation; // a sentence or two about the style
result.note; // the "not a diagnosis" reminder
```

## Scoring

Half of the items measure **anxiety** (worry about losing closeness) and half measure **avoidance** (discomfort with closeness). Four items in each half are worded the other way round, so their answers are flipped before averaging. Each average runs from 1 to 5 and counts as high when it is above 3.

| | Low avoidance | High avoidance |
|---|---|---|
| **Low anxiety** | secure | avoidant |
| **High anxiety** | anxious | fearful-avoidant |

An average near 3 is a close call, so show the two numbers next to the style. `scoreQuiz` throws unless it gets exactly 24 whole numbers from 1 to 5.

## MCP server

```json
{
  "mcpServers": {
    "attachment-style-quiz": {
      "command": "npx",
      "args": ["-y", "attachment-style-quiz"]
    }
  }
}
```

There is a single tool, `score_attachment_quiz`. Called with `{}`, it returns the questions and the answer scale so the assistant can ask them. Called with the answers, it returns the score:

```json
{ "answers": [4, 2, 2, 1, 5, 4, 4, 2, 3, 2, 2, 4, 5, 1, 4, 2, 3, 5, 4, 2, 4, 2, 2, 4] }
```

```json
{
  "style": "anxious",
  "anxiety": 4,
  "avoidance": 1.75,
  "explanation": "Your answers lean towards welcoming closeness while worrying about losing it. Silence or small changes may feel bigger to you than they were meant to be.",
  "note": "This is not a diagnosis. It is a self-reflection quiz with our own unvalidated questions, and the result can change with time, mood and relationship."
}
```

Answers are scored on your machine by this process; it saves nothing and sends nothing over the network itself.

## Use with pi

```sh
pi install npm:attachment-style-quiz
```

After that, [pi](https://pi.dev) can run the quiz in a session: ask to take it, and the `score_attachment_quiz` tool supplies the 24 statements, then turns your replies into a style and two averages. Every result carries the reminder that this is self-reflection and not a diagnosis. With pi, your answers pass through whichever model you have selected.

## License

Released under the MIT license. attachment-style-quiz comes from the team at Securely (https://securelyai.app/).
