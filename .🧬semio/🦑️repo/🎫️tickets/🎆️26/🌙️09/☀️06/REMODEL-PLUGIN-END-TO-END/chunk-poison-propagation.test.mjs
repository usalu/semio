import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
const root=process.cwd(),plugin="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin",job="🧰️framework/🔨️modules/🧵️job";
const source=path=>readFileSync(join(root,path),"utf8");
test("poison produces an invariant and the ingress preserves rather than contains it",()=>{
 const media=source(plugin+"/📜️declaration/🎞️media/🦀️.rs"),exchange=source(plugin+"/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs"),ingress=source(plugin+"/⚛️reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs"),verdict=source(job+"/🚧️turn-verdict/🦀️.rs");
 const start=media.indexOf("pub fn take_chunk_original"),end=media.indexOf("pub fn take_chunk(",start),body=media.slice(start,end);
 expect(body).toContain("TryLockError::WouldBlock)=>return Ok(false)");
 expect(body).toContain('TryLockError::Poisoned(_))=>return Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"original media chunk queue is poisoned").into())');
 expect(exchange).toContain("Err(failure)=>{original_media_failure=Some(failure);true}");
 expect(exchange).toContain("retain_decoded_exchange_failure(command, original_media_failure");
 expect(exchange).toContain("PluginCommandIngress::FailedDecoded{owner,failure,identity");
 expect(ingress).toContain("scoped_command_refusal(&failure).filter(|_| self.loan.state().is_none())");
 expect(ingress).toContain("return Err(failure)");
 expect(verdict).toContain("ValueRefusalKind::InvariantViolated=>return None");
});
