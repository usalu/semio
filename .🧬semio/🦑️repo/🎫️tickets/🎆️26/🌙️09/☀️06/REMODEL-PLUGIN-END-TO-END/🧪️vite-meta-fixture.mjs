const env = import.meta.env;
export const pick = name => env?.[name] || undefined;
