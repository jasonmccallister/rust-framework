//! Framework commands stay off a binary built without `builtin-commands`.
//!
//! `cargo test --all-features` enables that feature, so this file compiles to an empty harness
//! there. Run it with `cargo test --no-default-features --test builtin_commands`.

#![cfg(not(feature = "builtin-commands"))]

use laravel::Application;
use laravel::console::Console;
use laravel::testing::MakesConsoleRequests;

/// Greet someone.
#[laravel::console::command("greet")]
async fn greet(console: &mut Console) {
    console.line("Hello");
}

#[tokio::test]
async fn the_binary_keeps_application_commands_and_drops_framework_commands() {
    let app = Application::configure()
        .replace_env(laravel::config::Env::default())
        .with_commands(|commands, _| {
            commands.add::<greet>();
        })
        .create();

    let listed = app.command("list").await;
    listed
        .assert_successful()
        .assert_output_contains("greet")
        .assert_output_contains("List the available commands")
        .assert_output_contains("Display help for a command");

    let output = listed.output();
    for name in [
        "serve",
        "route:list",
        "key:generate",
        "migrate",
        "queue:work",
        "schedule:run",
        "cache:clear",
        "feature:purge",
    ] {
        assert!(!output.contains(name), "{name} is listed:\n{output}");
    }

    app.command("greet")
        .await
        .assert_successful()
        .assert_output_contains("Hello");

    app.command("serve")
        .await
        .assert_exit_code(2)
        .assert_error_output_contains("unknown command `serve`");

    app.command_args(std::iter::empty::<&str>())
        .await
        .assert_exit_code(2)
        .assert_error_output_contains("requires a subcommand");
}
