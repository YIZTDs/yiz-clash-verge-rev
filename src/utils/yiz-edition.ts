export const isYizEdition =
  import.meta.env.VITE_YIZ_EDITION === '1' ||
  import.meta.env.VITE_YIZ_EDITION === 'true'

export const isExternalGlobalState = (mode: unknown): boolean =>
  isYizEdition &&
  typeof mode === 'string' &&
  mode.trim().toLowerCase() === 'global'
