/** 🧭 Classifies observed startup capabilities using the site's three support states. */
export function classifyCapabilitiesV1(value) {
  return !["worker","suspending","promising","streaming","decompression"].every(key => value[key] === true)
    ? "none" : value.indexedDB === true && value.locks === true ? "full" : "unsaved";
}

/** 🪟 Invokes the authored self-contained predicate with the browser realm window. */
export function browserSupportExpressionV1(predicate) {
  return `(${predicate.toString()})(window)`;
}
