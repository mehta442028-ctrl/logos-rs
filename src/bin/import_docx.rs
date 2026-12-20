use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len()!=5 {
        eprintln!("Usage: import-docx <file.docx> <CODE> <Translation name> <language>\nAutomatic alignment has been removed. Explicit prepared links are read when present.");
        std::process::exit(2);
    }
    let base = logos_rs::importer::db_path();
    if !base.exists() { return Err("Install or build the bundled Bible database first".into()); }
    let report = logos_rs::personal_import::import_docx_prepared(&base, Path::new(&args[1]), &args[2], &args[3], &args[4])?;
    println!("{report} Restart LeVerbe Parallel to select the translation.");
    Ok(())
}
