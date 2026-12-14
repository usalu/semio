import {registerHooks} from "node:module";
registerHooks({resolve(specifier,context,next){return specifier==="bun:test"?{url:"node:test",shortCircuit:true}:next(specifier,context);}});
