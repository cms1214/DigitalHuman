import { networkService } from '@/utils/network-service'

export interface DigitalHumanPayload {
  engineeringId?: string
  projectId?: string
  modelID?: string
  modelURL?: string
  role_id?: string
  llm_id?: string
  rag_id?: string
  speakerId?: string
}

export interface ResolveResult {
  modelURL: string
  source: 'direct-url' | 'http-id' | 'file-id' | 'mapping' | 'cached'
  expiresAt?: number
}

type CacheEntry = { url: string; source: ResolveResult['source']; expiresAt?: number; ts: number }

const CACHE_KEY = 'modelUrlCache'

function isHttpUrl(value?: string): boolean {
  return !!value && /^https?:\/\//i.test(value)
}

function looksLikeUuidOrFileId(value?: string): boolean {
  if (!value) return false
  const uuid = /[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}/i
  const fileId = /^[A-Za-z0-9_\-]{16,}$/
  return uuid.test(value) || fileId.test(value)
}

function readCache(modelID?: string): CacheEntry | null {
  try {
    if (!modelID) return null
    const raw = localStorage.getItem(CACHE_KEY)
    if (!raw) return null
    const obj = JSON.parse(raw || '{}') as Record<string, CacheEntry>
    const hit = obj[modelID]
    if (!hit) return null
    if (hit.expiresAt && Date.now() > hit.expiresAt) return hit // 过期也先返回用于回退
    return hit
  } catch { return null }
}

function writeCache(modelID: string, entry: CacheEntry) {
  try {
    const raw = localStorage.getItem(CACHE_KEY)
    const obj = raw ? (JSON.parse(raw) as Record<string, CacheEntry>) : {}
    obj[modelID] = entry
    // 简单淘汰策略：最多 100 条
    const keys = Object.keys(obj)
    if (keys.length > 100) {
      keys.sort((a, b) => (obj[a].ts || 0) - (obj[b].ts || 0))
      while (Object.keys(obj).length > 100) {
        const k = keys.shift()
        if (k) delete obj[k]
      }
    }
    localStorage.setItem(CACHE_KEY, JSON.stringify(obj))
  } catch {}
}

async function loadModelMap(): Promise<Record<string, string>> {
  try {
    const res = await fetch('/model-map.json', { cache: 'no-cache' })
    if (!res.ok) return {}
    return await res.json()
  } catch { return {} }
}

export async function resolveModelUrl(payload: DigitalHumanPayload): Promise<ResolveResult | null> {
  try {
    // 1) 已给出直链
    if (isHttpUrl(payload.modelURL)) {
      return { modelURL: payload.modelURL!, source: 'direct-url' }
    }

    // 2) modelID 是 http 直链
    if (isHttpUrl(payload.modelID)) {
      return { modelURL: payload.modelID!, source: 'http-id' }
    }

    const modelID = payload.modelID

    // 3) 命中缓存
    const cached = readCache(modelID)
    if (cached) {
      return { modelURL: cached.url, source: 'cached', expiresAt: cached.expiresAt }
    }

    // 4) 文件ID/UUID 走下载接口
    if (looksLikeUuidOrFileId(modelID)) {
      try {
        const url = await networkService.getDownloadUrl(modelID!)
        if (url) {
          writeCache(modelID!, { url, source: 'file-id', ts: Date.now() })
          return { modelURL: url, source: 'file-id' }
        }
      } catch {}
    }

    // 5) 业务ID查本地映射
    if (modelID) {
      const map = await loadModelMap()
      const key = modelID.includes(':') ? modelID : modelID.toUpperCase()
      const url = map[key] || map[modelID] || map[modelID.toUpperCase()] || ''
      if (isHttpUrl(url)) {
        writeCache(modelID, { url, source: 'mapping', ts: Date.now() })
        return { modelURL: url, source: 'mapping' }
      }
    }

    return null
  } catch {
    return null
  }
}




