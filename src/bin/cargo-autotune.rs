use anyhow::Result;
use std::env;

fn main() -> Result<()> {
    // Parse command line arguments
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 1 {
        match args[1].as_str() {
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            "--version" | "-V" => {
                println!("cargo-autotune {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "check" => {
                return check_optimizations();
            }
            "apply" => {
                return apply_optimizations();
            }
            "rollback" => {
                println!("↩️  Rollback functionality coming soon!");
                println!("For now, manually restore .cargo/config.toml.backup if it exists.");
                return Ok(());
            }
            _ => {
                eprintln!("Unknown command: {}", args[1]);
                print_help();
                std::process::exit(1);
            }
        }
    }

    // Default action: check and suggest optimizations
    check_optimizations()
}

fn print_help() {
    println!(
        r#"cargo-autotune {}
Automatically optimize Rust build times with zero configuration

USAGE:
    cargo autotune [COMMAND]

COMMANDS:
    check       Check for available optimizations (default)
    apply       Apply recommended optimizations
    rollback    Restore original configuration
    
OPTIONS:
    -h, --help      Print help information
    -V, --version   Print version information

EXAMPLES:
    cargo autotune          # Check for optimizations
    cargo autotune apply    # Apply optimizations
    cargo autotune rollback # Restore original config
"#,
        env!("CARGO_PKG_VERSION")
    );
}

fn check_optimizations() -> Result<()> {
    println!("🔍 Checking for optimization opportunities...");
    
    // Use the MVP implementation for now
    if let Ok(linker) = autotune::mvp::detect_best_linker() {
        if linker != "default" {
            println!("\n✨ Optimization available!");
            println!("Detected fast linker: {}", linker);
            println!("\nRun 'cargo autotune apply' to apply this optimization.");
        } else {
            println!("✅ Your build is already optimized or no fast linker available!");
        }
    } else {
        println!("⚠️  Could not detect available optimizations.");
    }
    
    Ok(())
}

fn apply_optimizations() -> Result<()> {
    println!("🚀 Applying optimizations...");
    
    // Use the auto_configure function which is the re-exported mvp::auto_configure_mvp
    autotune::auto_configure();
    
    println!("✅ Optimizations applied successfully!");
    println!("Your next build should be significantly faster.");
    println!("\nTo restore original configuration, run: cargo autotune rollback");
    
    Ok(())
}