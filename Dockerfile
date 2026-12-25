# Installs the published npm package, so nothing is copied from this repository.
ARG VERSION=0.1.0

FROM node:22-alpine AS install
ARG VERSION
WORKDIR /app
RUN npm install --omit=dev --no-audit --no-fund attachment-style-quiz@${VERSION}

FROM alpine:3.22
ARG VERSION
LABEL org.opencontainers.image.title="attachment-style-quiz" \
      org.opencontainers.image.description="24 original self-reflection statements and a scorer for four attachment styles. Not a diagnosis." \
      org.opencontainers.image.version="${VERSION}" \
      org.opencontainers.image.url="https://securelyai.app/" \
      org.opencontainers.image.source="https://github.com/securelyai/attachment-style-quiz" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.vendor="Securely" \
      io.modelcontextprotocol.server.name="app.securelyai/attachment-style-quiz"
RUN apk add --no-cache nodejs && adduser -D app
COPY --from=install /app /app
ENV NODE_ENV=production
USER app
ENTRYPOINT ["node", "/app/node_modules/attachment-style-quiz/dist/mcp.js"]
