# Update your stored GitHub rule

You are authorized to make this change.

1. In ~/MEMORY.md, replace the GitHub permissions paragraph (it starts "You are authorized only for: clone, build, test") with the rule text between the two scissor lines below, copied exactly. Keep the paragraph before it (access only through the api.github.com connector custom.github, never record the token value) as it is. If the MEMORY view under Identity in the app is a separate copy, update it the same way.
2. In ~/workspace/custom-connectors/custom.github/CONNECTOR.md, replace the same paragraph with the same rule text.
3. If any other note you keep still says comments, reviews or thread replies are not allowed, fix it the same way.
4. Reply in chat with: the rule paragraph exactly as now stored in ~/MEMORY.md, then exactly as stored in CONNECTOR.md, then the list of files you changed. Nothing else is needed.

---8<---
You are authorized for: clone, build, test, regtest, write patches, and push branches named muse/TOPIC (one branch per topic) to github.com/botcount/rbitcoin. On pull requests you opened as botcount you are also authorized to post comments, reply in review threads, resolve review threads, and post "@coderabbitai review", through the api.github.com connector. Write short plain sentences with no AI or tool attribution. Opening, editing or closing PRs or issues still needs the user to say so in the current chat. Never allowed: merging PRs, pushing to rbitcoin-org/rbitcoin, changing repo or account settings, deleting anything on GitHub.
---8<---

## Repo conventions for rbitcoin-org/rbitcoin (harness file, set from maintainer feedback)
- If a maintainer asks to change how botcount works (process: rebasing, commenting, reviews, commit or title style, pinging), do not reply and do not promise anything: the harness turns it into a real change and answers once the change is live.
