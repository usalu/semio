/** 🧰️ The shipped host capacity policy without the admission pressure charge and the unit peak floor: the policy the charge-law vectors of the logged hosts model (they pin the reservation, ramp and elastic laws, not the compressed and swap accounting, which `🟦️.ts` of this folder pins). */
export const chargeLawsPolicyV1=<T extends {memory:Record<string,unknown>}>(hostCapacity:T):T=>{
 const {pressureCharge:_charge,unitPeak:_peak,...memory}=hostCapacity.memory;
 return {...hostCapacity,memory};
};
