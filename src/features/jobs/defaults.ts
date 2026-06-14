import type { JobOptions } from '@/types/job'

/** 无损默认：剥离元数据；未缩小时不写出（与后端 `JobOptions::default()` 一致） */
export const defaultLosslessOptions = (): JobOptions => ({
  stripMetadata: true,
  losslessWriteEvenIfLarger: false,
})

/** 转换默认：WebP q80；元数据经重编码本就被丢弃（stripMetadata 仅影响无损路径） */
export const defaultConvertOptions = (): JobOptions => ({
  stripMetadata: false,
  targetFormat: 'webp',
  jpegQuality: 85,
  webpLossless: false,
  webpQuality: 80,
})
