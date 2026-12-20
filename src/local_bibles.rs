//! Locally supplied Bible texts. They are not part of the public repository.
use std::{collections::HashSet,io::Read,path::{Path,PathBuf}};
use serde::Deserialize;
use rusqlite::{Connection,params};
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Bundle{version:u32,translations:Vec<Text>}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Text{code:String,name:String,digest:String,verses:Vec<Verse>}
#[derive(Deserialize)]#[serde(deny_unknown_fields)]struct Verse{book:i64,chapter:i64,verse:i64,text:String}
pub fn resource_path()->Option<PathBuf>{
 if let Some(p)=std::env::var_os("LEVERBE_LOCAL_BIBLES"){return Some(p.into())}
 let exe=std::env::current_exe().ok()?;let dir=exe.parent()?;
 [dir.join("../share/leverbe-parallel/local-bibles.json.gz"),dir.join("data/local-bibles.json.gz")].into_iter().find(|p|p.is_file())
}
pub fn install(source_db:&Path,file:&Path)->Result<Vec<String>,Box<dyn std::error::Error>>{
 let mut data=String::new();flate2::read::GzDecoder::new(std::fs::File::open(file)?).take(100_000_001).read_to_string(&mut data)?;
 if data.len()>100_000_000{return Err("Local Bible bundle exceeds 100 MB".into())}
 let bundle:Bundle=serde_json::from_str(&data)?;
 if bundle.version!=1 || bundle.translations.len()>16{return Err("Unsupported local Bible bundle".into())}
 let mut codes=HashSet::new();
 for t in &bundle.translations {
  if t.code.len()<2 || t.code.len()>16 || !t.code.chars().all(|c|c.is_ascii_uppercase()||c.is_ascii_digit()||c=='_') || !codes.insert(&t.code) || t.name.is_empty() || t.digest.len()!=64 {return Err("Invalid local Bible metadata".into())}
  let mut refs=HashSet::new();for v in &t.verses {if !(1..=66).contains(&v.book)||!(1..=200).contains(&v.chapter)||!(1..=200).contains(&v.verse)||v.text.trim().is_empty()||!refs.insert((v.book,v.chapter,v.verse)){return Err("Invalid or duplicate local Bible verse".into())}}
 }
 let personal=crate::personal_import::personal_db_path()?;if let Some(dir)=personal.parent(){std::fs::create_dir_all(dir)?;}if !personal.exists(){std::fs::copy(source_db,&personal)?;}
 let mut conn=Connection::open(&personal)?;let tx=conn.transaction()?;
 tx.execute_batch("CREATE TABLE IF NOT EXISTS local_bible_imports(code TEXT PRIMARY KEY,digest TEXT NOT NULL);")?;
 let mut added=Vec::new();
 for t in bundle.translations {
  let current:Option<String>=tx.query_row("SELECT digest FROM local_bible_imports WHERE code=?1",[&t.code],|r|r.get(0)).ok();
  if current.as_deref()==Some(t.digest.as_str()){continue}
  let existing:Option<i64>=tx.query_row("SELECT id FROM translations WHERE code=?1",[&t.code],|r|r.get(0)).ok();
  if existing.is_some() && current.is_none(){return Err(format!("{} already exists as a personal translation; it has not been replaced",t.code).into())}
  let tid=if let Some(id)=existing {
   tx.execute("DELETE FROM words WHERE translation_id=?1",[id])?;tx.execute("DELETE FROM verses WHERE translation_id=?1",[id])?;tx.execute("DELETE FROM books WHERE translation_id=?1",[id])?;tx.execute("UPDATE translations SET name=?1,lang='nb',rtl=0,tagged=0 WHERE id=?2",params![t.name,id])?;id
  }else{
   let sort:i64=tx.query_row("SELECT COALESCE(MAX(sort),0)+1 FROM translations",[],|r|r.get(0))?;
   tx.execute("INSERT INTO translations(code,name,lang,rtl,tagged,sort)VALUES(?1,?2,'nb',0,0,?3)",params![t.code,t.name,sort])?;tx.last_insert_rowid()
  };
  let mut books=std::collections::BTreeMap::<i64,i64>::new();
  {let mut stmt=tx.prepare("INSERT INTO verses(translation_id,book,chapter,verse,text)VALUES(?1,?2,?3,?4,?5)")?;
   for v in t.verses {stmt.execute(params![tid,v.book,v.chapter,v.verse,v.text])?;let ch=books.entry(v.book).or_insert(0);*ch=(*ch).max(v.chapter);}}
  for (book,chapters)in books{tx.execute("INSERT INTO books(translation_id,nr,name,section,chapters)VALUES(?1,?2,?3,?4,?5)",params![tid,book,crate::study::book_name(book),if book<40{0}else{1},chapters])?;}
  crate::personal_import::insert_unlinked(&tx,tid)?;
  tx.execute("INSERT OR REPLACE INTO local_bible_imports VALUES(?1,?2)",params![t.code,t.digest])?;added.push(t.code);
 }
 if !added.is_empty(){tx.execute_batch("INSERT INTO verses_fts(verses_fts)VALUES('rebuild');")?;}
 tx.commit()?;Ok(added)
}
