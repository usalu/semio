/** ➕️ The label of a command that opens a form before it runs: it ends in one ellipsis, also where its author already wrote one.
 * @see https://developer.apple.com/design/human-interface-guidelines/menus
 */
export function ellipsisLabelV1(label: string): string {
  return /(…|\.\.\.)$/u.test(label) ? label : `${label}…`;
}
