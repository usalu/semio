export function csvIdentifier(value) {
  return value.startsWith("'") || /^[\s]*[=+@-]|^[\t\r\n]/.test(value) ? "'" + value : value;
}
