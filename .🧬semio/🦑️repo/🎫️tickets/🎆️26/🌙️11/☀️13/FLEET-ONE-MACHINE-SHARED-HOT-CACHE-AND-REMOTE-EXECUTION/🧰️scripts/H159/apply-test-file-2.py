import sys,os
sys.path.insert(0,os.path.dirname(__file__))
from lib import *
B=LIB+"🏗️build/🔬️test-file/"
S="stage-1"
edit(S,B+"🟦️.ts",'''(row.ranOn===undefined?"":testFileTextV1(language,"row.ran-on",{origin:row.ranOn})),ran=''','''(row.ranOn===undefined?"":testFileTextV1(language,"row.ran-on",{origin:row.ranOn}))+(row.ranHere===undefined?"":testFileTextV1(language,"row.ran-here",{reason:row.ranHere})),ran=''')
edit(S,B+"🟦️.ts",'''  return row.status==="passed"?testFileTextV1(language,"row.passed",ran)''','''  if(row.unverified!==undefined)return testFileTextV1(language,"row.not-verified",{file:row.file,suite:row.suite,missing:testFileUnmetTextV1(language,row.unverified)});
  return row.status==="passed"?testFileTextV1(language,"row.passed",ran)''')
edit(S,B+"🟦️.ts",'''/** 🖨️ Renders a result''','''/** 🗣️ Names the needs no machine met, in the chosen language. */
export function testFileUnmetTextV1(language:TestFileLanguageV1,unmet:readonly TestFileUnmetV1[]):string{
 return unmet.map(row=>testFileTextV1(language,row.kind==="managed"?"needs.managed":row.kind==="system"?"needs.system":"needs.condition",{id:row.id})).join(", ");
}

/** 🖨️ Renders a result''')
