export type OutputMode = 'alongsideSource' | 'fixedDirectory'

export type OutputSettings = {
  mode: OutputMode
  fixedDirectory: string | null
}
