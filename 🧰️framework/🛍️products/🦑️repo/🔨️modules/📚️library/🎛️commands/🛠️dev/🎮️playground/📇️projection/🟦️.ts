/** 📇️ Reads a projection only while its receipt and output fingerprint remain current. */
export function currentProjectionV1<T>(fingerprint:()=>string,read:()=>T,current:()=>boolean):T|undefined {
  try {
    const before = fingerprint();
    const value = read();
    return current() && before === fingerprint() ? value : undefined;
  } catch {
    return undefined;
  }
}
