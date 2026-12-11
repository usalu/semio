import{expect,test}from"bun:test";
import vectors from "./🔣️.json" with {type:"json"};
import{sliceUnmeasuredBookingV1}from"../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs";

/** 🌫️ Contract: a load with no measured peak is booked at the declared guess, never above its share of the memory free above the reserve.
 * @see ../../🏗️composition/🌐️host/👷️slice-pool/🧱️limit/🟨️.mjs */
for(const vector of vectors.cases)test(vector.name,()=>{expect(sliceUnmeasuredBookingV1(vector.input)).toBe(vector.megabytes);});
