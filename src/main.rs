mod git;
mod ai;

use ai::AiClient;
use anyhow::{Context, Result};
use clap::Parser;
use inquire::Select;
use std::process::Command;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// The Ollama model to use
    #[arg(short, long, default_value = "qwen2.5-coder:latest")]
    model: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    println!("🔍 Analyzing staged changes...");
    let diff = git::get_staged_diff()
        .context("Failed to get staged changes. Are there any staged changes?")?;

    println!("🤖 Generating commit messages using {}...", args.model);
    let ai_client = AiClient::new(args.model);
    let response = ai_client.generate_commit_message(&diff).await
        .context("Failed to generate commit message from Ollama")?;

    let messages: Vec<String> = response
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().to_string())
        .collect();

    if messages.is_empty() {
        println!("❌ AI failed to generate any messages.");
        return Ok(());
    }

    let selection = Select::new("Choose a commit message:", messages).prompt()?;

    println!("📝 Committing with message: \"{}\"", selection);
    
    let status = Command::new("git")
        .args(["commit", "-m", &selection])
        .status()
        .context("Failed to execute git commit command")?;

    if status.success() {
        println!("✅ Changes committed successfully!");
    } else {
        println!("❌ Git commit failed.");
    }

    Ok(())
}
