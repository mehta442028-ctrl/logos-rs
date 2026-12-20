#!/usr/bin/env python3
"""Package user-provided TXT Bibles locally. Never upload texts to the public repo."""
from pathlib import Path
import argparse,collections,gzip,hashlib,json,re
BOOKS='GEN EXO LEV NUM DEU JOS JDG RUT 1SA 2SA 1KI 2KI 1CH 2CH EZR NEH EST JOB PSA PRO ECC SNG ISA JER LAM EZK DAN HOS JOL AMO OBA JON MIC NAM HAB ZEP HAG ZEC MAL MAT MRK LUK JHN ACT ROM 1CO 2CO GAL EPH PHP COL 1TH 2TH 1TI 2TI TIT PHM HEB JAS 1PE 2PE 1JN 2JN 3JN JUD REV'.split()
def parse(path):
 verses={};chapter=None;last=None;chapters=set()
 for line in path.read_text(encoding='utf-8-sig').splitlines():
  line=line.strip()
  if line=='CHAPTER ERROR REPORT':break
  m=re.search(r'\(([A-Z0-9]+)\.(\d+)\)\s*$',line)
  if m:
   if m[1] not in BOOKS:raise ValueError('Unknown book '+m[1])
   chapter=(BOOKS.index(m[1])+1,int(m[2]));chapters.add(chapter);last=None;continue
  if not chapter or not line:continue
  m=re.match(r'^(\d+)\s+(.+)$',line)
  if not m:raise ValueError(f'Unrecognized line in {path.name} {chapter}: {line[:100]}')
  key=(*chapter,int(m[1]));text=m[2]
  if key in verses:raise ValueError('Duplicate verse '+str(key))
  verses[key]=text
 if len(chapters)!=1189:raise ValueError(f'{path.name}: expected 1189 chapter headings, found {len(chapters)}')
 return [dict(book=b,chapter=c,verse=v,text=t) for (b,c,v),t in sorted(verses.items())]
if __name__=='__main__':
 p=argparse.ArgumentParser();p.add_argument('folder',type=Path);p.add_argument('output',type=Path);a=p.parse_args();texts=[]
 for filename,code,name in [('2011','NO2011','Bibel2011 — supplied text'),('2024','NO2024','Bibel2024 — supplied text'),('BGO','BGO','Bibelen Guds Ord — supplied text'),('NB88','NB88','Norsk Bibel 1988 — supplied text')]:
  path=a.folder/(filename+'.txt');verses=parse(path);digest=hashlib.sha256(path.read_bytes()).hexdigest();texts.append(dict(code=code,name=name,digest=digest,verses=verses));print(code,len(verses),'verses; 1 Samuel 9:',sum(v['book']==9 and v['chapter']==9 for v in verses))
 a.output.parent.mkdir(parents=True,exist_ok=True);a.output.write_bytes(gzip.compress(json.dumps(dict(version=1,translations=texts),ensure_ascii=False,separators=(',',':')).encode(),mtime=0));print('Private local bundle:',a.output)
