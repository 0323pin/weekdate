use std::process::Command;
use std::time::{Duration, Instant};

use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
use tray_icon::TrayIconBuilder;

const REFRESH: Duration = Duration::from_secs(300);

/// Same as: LC_TIME=sv_SE.UTF-8 date +'v%V %a %b %d'
/// Returns None if `date` can't be run.
fn label() -> Option<String> {
    let out = Command::new("/bin/date")
        .env("LC_TIME", "sv_SE.UTF-8")
        .arg("+v%V %a %b %d")
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn main() {
    let mut event_loop = EventLoopBuilder::new().build();
    // Menu-bar-only app: no Dock icon
    event_loop.set_activation_policy(ActivationPolicy::Accessory);

    let mut tray = None;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            // On macOS the tray item must be created once the event loop is running
            Event::NewEvents(StartCause::Init) => {
                tray = Some(
                    TrayIconBuilder::new()
                        .with_title(label().unwrap_or_else(|| "v?".to_string()))
                        .build()
                        .expect("failed to create status item"),
                );
                *control_flow = ControlFlow::WaitUntil(Instant::now() + REFRESH);
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                if let (Some(t), Some(text)) = (&tray, label()) {
                    t.set_title(Some(text));
                }
                *control_flow = ControlFlow::WaitUntil(Instant::now() + REFRESH);
            }
            _ => {}
        }
    });
}
