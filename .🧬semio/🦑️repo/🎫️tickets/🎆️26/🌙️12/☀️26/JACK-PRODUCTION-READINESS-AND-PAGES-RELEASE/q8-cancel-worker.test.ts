import {describe,expect,it} from "bun:test";
import {shardClientTestDependenciesV1} from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/📮️shard-client/🟦️.ts";
import {registerCancelJobReplyTests} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🛑️cancel-job-reply/🟦️.ts";
await registerCancelJobReplyTests({describe,expect,it} as never,shardClientTestDependenciesV1(),{directory:"",url:""});
