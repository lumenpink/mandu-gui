//! Entrypoint do mandu-gui para Debian Linux (X11 / Wayland).

use clap::Parser;
use mandu_gui::{has_graphic_display, run_embedded_tui, should_use_tui, ManduApp};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "mandu-gui",
    version,
    about = "Interface Gráfica GPU nativa e Terminal (TUI) para o Mandu"
)]
struct Args {
    #[arg(short, long, help = "Caminho da raiz do cofre de notas")]
    vault: Option<PathBuf>,

    #[arg(value_name = "ARQUIVO", help = "Nota Markdown opcional para abrir")]
    file: Option<PathBuf>,

    #[arg(long, help = "Forçar modo de interface de terminal (TUI)")]
    tui: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let (vault, file) = mandu_core::vault::resolve_vault_and_file(args.vault, args.file);
    let has_display = has_graphic_display();

    if should_use_tui(args.tui, has_display) {
        if !args.tui && !has_display {
            eprintln!(
                "Aviso: Servidor gráfico não detectado ($DISPLAY / $WAYLAND_DISPLAY ausentes)."
            );
            eprintln!("Iniciando interface de terminal (TUI) integrada...");
        }
        return run_embedded_tui(Some(vault), file);
    }

    let native_options = eframe::NativeOptions::default();
    let app_vault = vault.clone();
    let app_file = file.clone();
    if let Err(err) = eframe::run_native(
        "Mandu",
        native_options,
        Box::new(move |_cc| {
            Ok(Box::new(ManduApp::new_with_vault(
                Some(app_vault),
                app_file,
            )))
        }),
    ) {
        eprintln!("Falha ao inicializar contexto gráfico GPU: {err}");
        eprintln!("Executando fallback para interface de terminal (TUI)...");
        return run_embedded_tui(Some(vault), file);
    }

    Ok(())
}
