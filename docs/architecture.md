# Architecture

AVIRITI launches as a single native window driven by Rust. The desktop host uses winit for its window and event loop, Wry for embedding, and the Windows Evergreen WebView2 Runtime for rendering. The first release target is Windows x64. The portable core runs in Linux CI.

```mermaid
flowchart TD
    W["winit window"] --> T["Bundled toolbar"]
    W --> P["Web page view"]
    T -->|"Typed commands"| H["Rust desktop host"]
    H -->|"Validate destinations"| C["Browser core"]
    H -->|"Navigate or reload"| P
    P -->|"Page load events"| H
```

The toolbar serves bundled assets from an application protocol, with a restrictive content security policy and an allowlist for accepted messages. The page view handles ordinary web content without a host IPC handler. The host strips no site protections, validates destinations, and encodes text before passing it to the toolbar. The preview uses a private WebView2 profile for page content.

The planned local-model adapter will run requests off the UI thread. The host will provide explicit, user-selected context and parse model replies into typed proposals. Proposal review and execution policy belong in Rust. Keep engine-specific code at the desktop boundary until a second engine or platform establishes what a shared adapter actually needs to expose.

## Rendering decision

Wry gives AVIRITI direct control of window composition without requiring a JavaScript build toolchain. WebView2 provides broad Chromium compatibility and Evergreen updates. The desktop team owns interoperability checks for features affected by embedding, including authentication, extensions, accessibility, and download handling. Evaluate CEF if a verified user requirement needs embedding controls outside WebView2. Reevaluate Servo against representative workflows when considering engine independence.

References

- [Wry child WebViews and window integration](https://docs.rs/wry/latest/wry/)
- [WebView2 development and runtime guidance](https://learn.microsoft.com/microsoft-edge/webview2/concepts/developer-guide)
- [Differences between Edge and WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/browser-features)
- [Servo embedding](https://servo.org/)
