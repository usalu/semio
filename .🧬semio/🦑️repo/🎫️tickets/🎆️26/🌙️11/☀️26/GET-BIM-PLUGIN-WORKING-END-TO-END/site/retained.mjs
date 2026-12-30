export const editedDocuments = (before, after) => after.filter(([key, bytes]) => {
  const previous = before.find(([oldKey]) => oldKey === key)?.[1];
  return !previous || previous.length !== bytes.length || bytes.some((byte, index) => byte !== previous[index]);
});
export const matchesEditedDocument = (edited, downloaded) => edited.some(([, bytes]) => bytes.length === downloaded.length && bytes.every((byte, index) => byte === downloaded[index]));
