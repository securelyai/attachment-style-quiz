# attachment-style-quiz

Take a 24-statement attachment style quiz in a chat with your AI assistant. The assistant reads out the statements, you rate each one from 1 to 5, and this MCP server works out where you land: secure, anxious, avoidant or fearful-avoidant.

**This is not a diagnosis.** The statements are our own, written for self-reflection, and have had no clinical validation.

> Before copying a command, replace `<namespace>` with the publisher's Docker ID.

## Usage

Tell your MCP client to launch the image:

```json
{
  "mcpServers": {
    "attachment-style-quiz": {
      "command": "docker",
      "args": ["run", "-i", "--rm", "<namespace>/attachment-style-quiz"]
    }
  }
}
```

To check that it starts, run the same thing in a terminal and press Ctrl+D to end it:

```sh
docker run -i --rm <namespace>/attachment-style-quiz
```

Leaving out `-i` closes the input the server listens on, and it exits.

## How a session goes

1. The assistant calls `score_attachment_quiz` with no arguments and receives the statements and the rating scale.
2. You answer them in the chat.
3. The assistant calls the tool again with `answers`, a list of 24 whole numbers in the original order.
4. Back come the style, separate anxiety and avoidance averages, a short explanation and the reminder above.

The container writes no files and contacts no other service. What you type in the chat is still handled by the assistant you use.

## Image details

- Tags: `0.1.0` and `latest`
- Process: Node.js on Alpine, non-root
- Platform: linux/amd64 only; Apple Silicon and other arm64 hosts can run it through emulation with `docker run --platform linux/amd64`
- Code: https://github.com/securelyai/attachment-style-quiz
- License: MIT

Made by Securely, https://securelyai.app/
