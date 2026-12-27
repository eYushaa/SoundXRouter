//! UI files compiled into the executable.

macro_rules! assets {
    ($($name:literal => $mime:expr),* $(,)?) => {
        pub fn get(name: &str) -> Option<(&'static str, &'static [u8])> {
            match name {
                $($name => Some(($mime, include_bytes!(concat!("../static/", $name)).as_slice())),)*
                _ => None,
            }
        }
    };
}

const CSS: &str = "text/css; charset=utf-8";
const JS: &str = "text/javascript; charset=utf-8";

assets! {
    "style.css" => CSS,
    "mixer.css" => CSS,
    "themes.css" => CSS,
    "layout.css" => CSS,
    "flexgap.css" => CSS,
    "tutorial.css" => CSS,
    "custom-select.css" => CSS,
    "i18n.js" => JS,
    "tutorial-i18n.js" => JS,
    "custom-select.js" => JS,
    "tutorial.js" => JS,
    "script.js" => JS,
    "logo.ico" => "image/x-icon",
}

pub fn index() -> String {
    let html = include_str!("../templates/index.html").replace("{{version}}", crate::VERSION);
    #[cfg(has_updater)]
    let html = html.replace("</body>", "<script src=\"/static/updater.js\"></script></body>");
    html
}
