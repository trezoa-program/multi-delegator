import { useMemo } from 'react'
import { createTrezoaRpc } from 'gill'
import { useClusterConfig } from '@/hooks/use-cluster-config'

export function useRpc() {
  const { url } = useClusterConfig()
  return useMemo(() => createTrezoaRpc(url), [url])
}
