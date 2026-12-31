mod view;
use slint::ComponentHandle;
slint::include_modules!();
fn main() -> Result<(), slint::PlatformError> {
    MainWindow::new()?.run()
}
