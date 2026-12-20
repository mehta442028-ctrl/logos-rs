//! Literal word comparison. Reconstruction is lossless; no semantic alignment is inferred.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct Token { pub text:String, pub kind:i32 }
pub fn diff(primary:&str,other:&str)->Vec<Token>{
 let a:Vec<_>=primary.split_whitespace().collect();let b:Vec<_>=other.split_whitespace().collect();
 let mut out=Vec::new();
 if a.len().saturating_mul(b.len())>1_000_000 {
  out.extend(a.into_iter().map(|s|Token{text:s.into(),kind:-1}));out.extend(b.into_iter().map(|s|Token{text:s.into(),kind:1}));return out;
 }
 let width=b.len()+1;let mut lengths=vec![0usize;(a.len()+1)*width];
 for i in (0..a.len()).rev(){for j in (0..b.len()).rev(){lengths[i*width+j]=if a[i]==b[j]{1+lengths[(i+1)*width+j+1]}else{lengths[(i+1)*width+j].max(lengths[i*width+j+1])};}}
 let(mut i,mut j)=(0,0);
 while i<a.len() || j<b.len(){
  if i<a.len() && j<b.len() && a[i]==b[j]{out.push(Token{text:a[i].into(),kind:0});i+=1;j+=1;}
  else if i<a.len() && (j==b.len() || lengths[(i+1)*width+j]>=lengths[i*width+j+1]){out.push(Token{text:a[i].into(),kind:-1});i+=1;}
  else{out.push(Token{text:b[j].into(),kind:1});j+=1;}
 }
 out
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn preserves_both_versions_with_repetitions_and_unicode(){for(a,b)in[("Gud sa: bli lys","Gud sa: det bli lys"),("a a b a","a b a a"),("før og etter","før etter"),("","extra text"),("word,","Word"),("א ב","א ג ב")]{let d=diff(a,b);assert_eq!(d.iter().filter(|t|t.kind!=1).map(|t|t.text.as_str()).collect::<Vec<_>>(),a.split_whitespace().collect::<Vec<_>>());assert_eq!(d.iter().filter(|t|t.kind!=-1).map(|t|t.text.as_str()).collect::<Vec<_>>(),b.split_whitespace().collect::<Vec<_>>());}}
 #[test]fn insert_delete_replace_and_identical(){assert!(diff("same text","same text").iter().all(|t|t.kind==0));assert_eq!(diff("a b","a")[1].kind,-1);assert_eq!(diff("a","a b")[1].kind,1);assert_eq!(diff("old","new").iter().map(|t|t.kind).collect::<Vec<_>>(),[-1,1]);}
}
