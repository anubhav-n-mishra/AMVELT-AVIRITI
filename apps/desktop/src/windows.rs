use std::borrow::Cow;
use std::error::Error;

use aviriti_browser_core::{MAX_ADDRESS_BYTES, address_destination, web_destination};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition, PhysicalSize};
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};
use wry::http::{Request, Response};
use wry::{NewWindowResponse, PermissionResponse, Rect, WebView, WebViewBuilder};

const SHELL_SCHEME: &str = "aviritishell";
const SHELL_URL: &str = "aviritishell://localhost/";
const SHELL_WEB_URL: &str = "http://aviritishell.localhost/";
const START_URL: &str = "https://example.com/";
const TOOLBAR_HEIGHT: f64 = 67.0;

enum Message {
    Navigate(String),
    Back,
    Forward,
    Reload,
    ShellReady,
    PageChanged(String),
}

struct Browser {
    // Drop the child views before their native parent.
    toolbar: WebView,
    page: WebView,
    window: Window,
    address: String,
}

struct App {
    proxy: EventLoopProxy<Message>,
    browser: Option<Browser>,
    startup_error: Option<Box<dyn Error>>,
}

pub fn run() -> Result<(), Box<dyn Error>> {
    let event_loop = EventLoop::<Message>::with_user_event().build()?;
    let mut app = App {
        proxy: event_loop.create_proxy(),
        browser: None,
        startup_error: None,
    };
    event_loop.run_app(&mut app)?;
    app.startup_error.map_or(Ok(()), Err)
}

fn shell_document(url: &str) -> bool {
    matches!(url, SHELL_URL | SHELL_WEB_URL)
}

fn shell_asset(_: wry::WebViewId<'_>, request: Request<Vec<u8>>) -> Response<Cow<'static, [u8]>> {
    let (status, mime, bytes): (u16, &str, &[u8]) = match request.uri().path() {
        "/" => (
            200,
            "text/html; charset=utf-8",
            include_bytes!("../ui/index.html"),
        ),
        "/style.css" => (
            200,
            "text/css; charset=utf-8",
            include_bytes!("../ui/style.css"),
        ),
        "/toolbar.js" => (
            200,
            "text/javascript; charset=utf-8",
            include_bytes!("../ui/toolbar.js"),
        ),
        _ => (404, "text/plain; charset=utf-8", b"Not found"),
    };

    Response::builder()
        .status(status)
        .header("Content-Type", mime)
        .header("X-Content-Type-Options", "nosniff")
        .header(
            "Content-Security-Policy",
            "default-src 'none'; script-src 'self'; style-src 'self'; form-action 'none'; base-uri 'none'; frame-ancestors 'none'",
        )
        .body(Cow::Borrowed(bytes))
        .expect("built-in response headers are valid")
}

fn bounds(window: &Window) -> (Rect, Rect) {
    let PhysicalSize { width, height } = window.inner_size();
    let toolbar_height = (TOOLBAR_HEIGHT * window.scale_factor()).round() as u32;
    let width = width.max(1);
    let toolbar_height = toolbar_height.min(height).max(1);
    (
        Rect {
            position: PhysicalPosition::new(0, 0).into(),
            size: PhysicalSize::new(width, toolbar_height).into(),
        },
        Rect {
            position: PhysicalPosition::new(0, toolbar_height as i32).into(),
            size: PhysicalSize::new(width, height.saturating_sub(toolbar_height).max(1)).into(),
        },
    )
}

impl Browser {
    fn new(
        event_loop: &ActiveEventLoop,
        proxy: EventLoopProxy<Message>,
    ) -> Result<Self, Box<dyn Error>> {
        let window = event_loop.create_window(
            Window::default_attributes()
                .with_title("AVIRITI")
                .with_visible(false)
                .with_inner_size(LogicalSize::new(1200, 780))
                .with_min_inner_size(LogicalSize::new(430, 340)),
        )?;

        let (toolbar_bounds, page_bounds) = bounds(&window);
        let toolbar_proxy = proxy.clone();
        let toolbar = WebViewBuilder::new()
            .with_url(SHELL_URL)
            .with_bounds(toolbar_bounds)
            .with_devtools(false)
            .with_custom_protocol(SHELL_SCHEME.into(), shell_asset)
            .with_navigation_handler(|url| shell_document(&url))
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_download_started_handler(|_, _| false)
            .with_ipc_handler(move |request| {
                if !shell_document(&request.uri().to_string()) {
                    return;
                }
                let message = match request.body().as_str() {
                    "back" => Message::Back,
                    "forward" => Message::Forward,
                    "reload" => Message::Reload,
                    "ready" => Message::ShellReady,
                    body => {
                        let Some(address) = body.strip_prefix("go:") else {
                            return;
                        };
                        if address.len() > MAX_ADDRESS_BYTES {
                            return;
                        }
                        Message::Navigate(address.to_owned())
                    }
                };
                let _ = toolbar_proxy.send_event(message);
            })
            .build_as_child(&window)?;

        let page = WebViewBuilder::new()
            .with_url(START_URL)
            .with_bounds(page_bounds)
            .with_focused(false)
            .with_incognito(true)
            .with_devtools(false)
            .with_general_autofill_enabled(false)
            .with_navigation_handler(|url| web_destination(&url).is_some())
            .with_new_window_req_handler(|_, _| NewWindowResponse::Deny)
            .with_download_started_handler(|_, _| false)
            .with_permission_handler(|_| PermissionResponse::Deny)
            .with_on_page_load_handler(move |_, url| {
                if web_destination(&url).is_some() {
                    let _ = proxy.send_event(Message::PageChanged(url));
                }
            })
            .build_as_child(&window)?;

        window.set_visible(true);
        toolbar.focus()?;

        Ok(Self {
            toolbar,
            page,
            window,
            address: START_URL.into(),
        })
    }

    fn resize(&self) -> wry::Result<()> {
        let (toolbar, page) = bounds(&self.window);
        self.toolbar.set_bounds(toolbar)?;
        self.page.set_bounds(page)
    }

    fn show_address(&self) -> Result<(), Box<dyn Error>> {
        let address = serde_json::to_string(&self.address)?;
        let back = self.page.can_go_back()?;
        let forward = self.page.can_go_forward()?;
        self.toolbar.evaluate_script(&format!(
            "window.updateToolbar({address}, {back}, {forward})"
        ))?;
        Ok(())
    }

    fn handle(&mut self, message: Message) -> Result<(), Box<dyn Error>> {
        match message {
            Message::Navigate(input) => {
                if let Some(url) = address_destination(&input) {
                    self.page.load_url(url.as_str())?;
                } else {
                    self.toolbar.evaluate_script("window.invalidAddress()")?;
                }
            }
            Message::Back => self.page.go_back()?,
            Message::Forward => self.page.go_forward()?,
            Message::Reload => self.page.reload()?,
            Message::ShellReady => self.show_address()?,
            Message::PageChanged(url) => {
                self.address = url;
                self.show_address()?;
            }
        }
        Ok(())
    }
}

impl ApplicationHandler<Message> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.browser.is_none() {
            match Browser::new(event_loop, self.proxy.clone()) {
                Ok(browser) => self.browser = Some(browser),
                Err(error) => {
                    self.startup_error = Some(error);
                    event_loop.exit();
                }
            }
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, event: Message) {
        if let Some(browser) = self.browser.as_mut()
            && let Err(error) = browser.handle(event)
        {
            eprintln!("Browser command failed: {error}");
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(browser) = self.browser.as_ref() else {
            return;
        };
        if id != browser.window.id() {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                if let Err(error) = browser.resize() {
                    eprintln!("Could not resize browser views: {error}");
                }
            }
            _ => {}
        }
    }
}
