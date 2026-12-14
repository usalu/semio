import {mock} from "bun:test";

const root=`${process.cwd()}/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation`;
const media=`${root}/📥️original-media/🟦️.ts`;
mock.module(media,()=>({SignedOriginalMediaOwner:class {},parseSignedOriginalMediaLoan:()=>{throw Error("unexpected original-media loan");},signedOriginalMediaAck:()=>{throw Error("unexpected original-media ACK");}}));
await import(`${root}/🎯️action-dispatch/🧪️tests/🟦️.test.ts`);
