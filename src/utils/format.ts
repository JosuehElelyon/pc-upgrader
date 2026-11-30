export function formatStorageGb(gb: number): string {
  if (gb >= 1000) {
    const tb = gb / 1000
    const rounded = Math.round(tb * 10) / 10
    if (Math.abs(rounded - Math.round(rounded)) < 0.05) {
      return `${Math.round(rounded)} TB`
    }
    return `${rounded.toFixed(1).replace('.', ',')} TB`
  }
  return `${gb} GB`
}
