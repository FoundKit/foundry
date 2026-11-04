#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    // When invoked via `cargo foundry ...`, cargo passes "foundry" as the first argument after cargo-foundry
    if args.len() > 1 && args[1] == "foundry" {
        let filtered: Vec<String> = std::iter::once(args[0].clone())
            .chain(args.into_iter().skip(2))
            .collect();
        foundry_cli::run_cli_with_args(filtered).await
    } else {
        foundry_cli::run_cli().await
    }
}
