# Product brief

AVIRITI is the personal edition of the browser project. It serves developers who want a lightweight browser workspace and AI help powered by a model they run locally.

## Milestones

| Milestone | Acceptance criteria |
| --- | --- |
| Desktop foundation | A reviewer can start the Windows app, open an HTTP(S) address, follow a link, reload, and navigate back and forward. Remote pages have no native host command bridge. |
| Developer browsing | A user can open, switch, and close tabs, use browser keyboard shortcuts, and visit localhost development servers. Navigation and permissions are visible and consistent across tabs. |
| Local model assistant | A user can connect an explicitly configured loopback model runtime and request a streamed answer over selected text from the active tab. Show which context will be sent, allow cancellation, and surface runtime and model errors. |
| User-reviewed assistance | A user sees the proposed action, target, and data before approving supported actions. The host rechecks the destination and permission at execution time. Each run can be cancelled. |
| Public preview | Windows smoke checks pass on a clean machine. Release notes list supported workflows, known limitations, and how to verify the binary. |

A local model adapter should first support one well-defined runtime contract, such as Ollama, with an interface shaped by the first real use case. Track model startup, time to first output, cancellation, and ordinary browser responsiveness before adding more providers.
