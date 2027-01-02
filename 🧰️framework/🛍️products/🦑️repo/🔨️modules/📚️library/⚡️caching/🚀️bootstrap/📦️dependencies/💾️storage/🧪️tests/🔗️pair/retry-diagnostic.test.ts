import{expect,test}from"bun:test";
import{ArtifactRelativePathChangedErrorV1}from"@semio-tech/framework-filesystem/observation/descriptor";
import{retryableDependencySyncErrorV1}from"../../🟦️.ts";

test("a changed path is tried again for the parent and the child, and never past a failed settlement",()=>{
 const fresh={aborted:false,unresolved:false,attempt:0},child=new ArtifactRelativePathChangedErrorV1("child","leaf");
 for(const error of[new ArtifactRelativePathChangedErrorV1("parent","leaf"),child])expect(retryableDependencySyncErrorV1(error,fresh)).toBe(true);
 expect(retryableDependencySyncErrorV1(new AggregateError([child],child.message),fresh)).toBe(false);
 for(const state of[{...fresh,aborted:true},{...fresh,unresolved:true},{...fresh,attempt:2}])expect(retryableDependencySyncErrorV1(child,state)).toBe(false);
});
