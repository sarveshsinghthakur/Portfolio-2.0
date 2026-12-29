fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(portfolio_lib::app::App);
}
