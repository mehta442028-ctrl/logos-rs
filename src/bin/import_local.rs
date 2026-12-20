fn main()->Result<(),Box<dyn std::error::Error>>{
 let file=std::env::args_os().nth(1).map(std::path::PathBuf::from).or_else(logos_rs::local_bibles::resource_path).ok_or("No local Bible bundle installed")?;
 let added=logos_rs::local_bibles::install(&logos_rs::importer::db_path(),&file)?;
 println!("Local Bibles available; added/updated: {}. No original-language connections guessed.",added.join(", "));Ok(())
}
