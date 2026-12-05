# Threat model

The desktop host trusts compiled toolbar assets and validates messages at the host boundary. Websites, downloaded bytes, local model responses, selected page text, and user-supplied addresses can contain untrusted instructions or data.

| Boundary | Preview behavior and design requirements |
| --- | --- |
| Page to host | The page view has no native message handler. Only the bundled toolbar presents a host command interface. The host checks the message source and uses a fixed command set. |
| Navigation and permissions | The host accepts HTTP(S) destinations without embedded credentials. New popups, downloads, and new site permission requests are denied in the preview. Loopback browsing is available for development. |
| State and logging | Page views use a private profile in the preview. Avoid logging URLs, full prompts, or site data. Site operators and the platform runtime still handle traffic and application data according to their own behavior. |
| Web page to model | Future page text must be treated as input data. Only send user-selected context to an explicitly configured local endpoint. Reject non-loopback endpoints in the first adapter and recheck redirects. |
| Model to host | Model output is a proposal. A typed allowlist and contextual validation determine eligible actions. Sensitive writes and submissions require explicit user confirmation. |
| Build pipeline | The PR workflows have read-only permissions, pinned actions, and no release-signing credentials. RustSec checks dependency advisories against the resolved lockfile. |

Revisit this document before adding downloads, persistent credentials, browser extensions, page inspection tools, or model-driven actions.
