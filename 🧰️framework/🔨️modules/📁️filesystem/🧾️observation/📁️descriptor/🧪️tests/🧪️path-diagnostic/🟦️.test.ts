import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{ArtifactRelativePathChangedErrorV1,artifactRelativeRefusalV1}from"../../🟦️.ts";
import rows from"./🔣️.json" with{type:"json"};
test("path descriptor refusals name only the bounded relative leaf and role",()=>{const db=new Database(":memory:");try{for(const row of rows){const e=new ArtifactRelativePathChangedErrorV1(row.role as "parent"|"child",row.leaf);expect(e.role).toBe(row.role);expect(e.leaf).toBe(row.expected);expect(artifactRelativeRefusalV1(e)).toBe("Current exact relative path descriptor changed");const result=db.query("select replace(?1, char(10), \x27?\x27) as leaf").get(row.leaf) as {leaf:string};expect(e.leaf).toBe(result.leaf);}expect(new ArtifactRelativePathChangedErrorV1("child","a".repeat(100)).leaf.length).toBe(64);}finally{db.close();}});
