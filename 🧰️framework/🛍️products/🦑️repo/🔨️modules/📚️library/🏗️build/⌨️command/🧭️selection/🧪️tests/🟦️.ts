import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{repositoryCommandKernelV1,repositoryCommandMemoryCappedV1}from"../🟦️.ts";
import operations from "../../../⚙️operations/🔣️catalog.json" with {type:"json"};
import fixture from"./🔣️.json";

test("the memory cap of a command process follows the fixture table and an independent SQLite model of the declared kinds and free verbs",()=>{
 const db=new Database(":memory:");
 try{
  for(const row of fixture.cases){
   const kind=repositoryCommandKernelV1(row.args,{}).kind,verb=row.args[0]!,model=db.query("select ((?1 in ('runtime','task','graph-current') and ?2 not in ('tools','reset','remote-execution','leases','doctor','capacity','fleet','scheduler','test-file','typecheck','land','limits')) or ?1 in ('cargo','cache','cache-ledger')) as capped").get(kind,verb)as{capped:number};
   expect(repositoryCommandMemoryCappedV1(row.args,{}),row.args.join(" ")).toBe(row.capped);
   expect(Boolean(model.capped),row.args.join(" ")).toBe(row.capped);
  }
 }finally{db.close();}
});

test("the advertised kernels and current graph refinement preserve child argument boundaries", () => {
 for (const row of operations.operations) {
  const kernel=row.name==="graph"?"graph-current":row.kernel;
  expect(kernel, row.name).toBe(repositoryCommandKernelV1([row.name], {}).kind);
 }
 expect(repositoryCommandKernelV1(["graph","--graph-policy=fresh"], {}).kind).toBe("runtime");
 expect(repositoryCommandKernelV1(["show","projects"], {}).kind).toBe("graph-current");
 expect(repositoryCommandKernelV1(["show","project","p"], {}).kind).toBe("runtime");
 expect(repositoryCommandKernelV1(["show","project","p","--graph-policy=current"], {}).kind).toBe("graph-current");
 expect(repositoryCommandKernelV1(["graph"], {SEMIO_BUILD_GRAPH_VERIFY:"1"}).kind).toBe("runtime");
 for (const child of ["--help", "--tasks"]) expect(repositoryCommandKernelV1(["cache", "status", "--", child], {}).kind).toBe("cache-ledger");
 expect(repositoryCommandKernelV1(["cache", "status", "--tasks"], {}).kind).toBe("cache");
});
