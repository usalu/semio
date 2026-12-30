export function csvIdentifier(value) {
  return /^[\s]*[=+@-]|^[\t\r\n]/.test(value) ? "'" + value : value;
}
