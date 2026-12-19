import { AlertCircle, CheckCircle2, Clock3 } from 'lucide-react';
import type { ConnectionStatus } from '../lib/types';

export function Status({ status }: { status: ConnectionStatus }) {
  const Icon = status === 'healthy' ? CheckCircle2 : status === 'error' ? AlertCircle : Clock3;
  const label = status === 'healthy' ? 'Connected' : status === 'error' ? 'Needs attention' : 'Not checked';
  return <span className={`status status-${status}`}><Icon size={13} strokeWidth={2.2}/>{label}</span>;
}
