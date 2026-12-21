import { useEffect, useState } from 'react';
import { ArrowRight, Database, ExternalLink, Plus, RefreshCw, Server, ShieldCheck, Trash2 } from 'lucide-react';
import { api } from '../lib/api';
import type { Connection } from '../lib/types';
import { relativeTime } from '../lib/format';
import { EmptyState, Loading } from '../components/Elements';
import { Status } from '../components/Status';

interface Props {
  revision: number;
  onAdd: () => void;
  onExplore: (id: number) => void;
  onNotify: (message: string, error?: boolean) => void;
  onChanged: () => void;
}

export function ConnectionsPage({ revision, onAdd, onExplore, onNotify, onChanged }: Props) {
  const [items, setItems] = useState<Connection[] | null>(null);
  const [error, setError] = useState('');
  const [busyId, setBusyId] = useState<number | null>(null);
  const [seq, setSeq] = useState(0);

  useEffect(() => {
    let active = true;
    api.get<Connection[]>('/connections')
      .then(data => { if (active) { setItems(data); setError(''); } })
      .catch(err => { if (active) setError(err instanceof Error ? err.message : 'Could not load connections'); });
    return () => { active = false; };
  }, [revision, seq]);

  async function verify(id: number) {
    setBusyId(id);
    try {
      await api.post(`/connections/${id}/check`);
      onNotify('Connection verified successfully.');
    } catch (err) { onNotify(err instanceof Error ? err.message : 'Connection check failed', true); }
    finally { setBusyId(null); setSeq(value => value + 1); onChanged(); }
  }

  async function remove(item: Connection) {
    if (!window.confirm(`Remove “${item.name}” from AlterScope? The target database will not be changed.`)) return;
    setBusyId(item.id);
    try {
      await api.remove(`/connections/${item.id}`);
      onNotify('Connection removed.');
      onChanged();
      setSeq(value => value + 1);
    } catch (err) { onNotify(err instanceof Error ? err.message : 'Could not remove connection', true); }
    finally { setBusyId(null); }
  }

  return <div className="page-content animate-in">
    <div className="page-heading heading-with-action"><div><div className="eyebrow">YOUR DATABASES</div><h1>Connections</h1><p>Organize and manage your PostgreSQL sources in one place.</p></div><button className="button button-primary" onClick={onAdd}><Plus size={17}/> Add connection</button></div>
    <div className="info-strip"><ShieldCheck size={18}/><span>Connection URLs are encrypted at rest. AlterScope only runs read-only PostgreSQL catalog queries against your databases.</span></div>
    <section className="panel panel-spaced">
      <div className="panel-heading"><div><h2>Saved databases <span className="heading-count">{items?.length ?? '—'}</span></h2><p>Check connectivity, browse schemas or remove a saved connection.</p></div><button className="icon-button" onClick={() => setSeq(n => n + 1)} aria-label="Refresh connections"><RefreshCw size={18}/></button></div>
      {!items && !error ? <Loading label="Loading connections…"/> : error ? <div className="panel-error" role="alert">{error}</div> : !items?.length ? <EmptyState icon={<Server size={26}/>} title="No databases connected" description="Connect your first PostgreSQL instance to begin exploring its tables, indexes and relationships." action={<button className="button button-primary" onClick={onAdd}><Plus size={16}/> Add a connection</button>}/> :
        <div className="connection-cards">{items.map(item => <div className="connection-card" key={item.id}>
          <div className="connection-main"><div className="connection-avatar"><Database size={22}/></div><div className="connection-ident"><h3>{item.name}</h3><div><Server size={13}/> {item.host} <span>·</span> {item.database_name}</div></div></div>
          <div className="connection-meta"><Status status={item.status}/><span className="connection-last">Checked {relativeTime(item.checked_at)}</span><span className="tls-caption">TLS: {item.ssl_mode}</span></div>
          <div className="connection-actions"><button className="button button-outline button-small" onClick={() => verify(item.id)} disabled={busyId !== null}><RefreshCw size={15} className={busyId === item.id ? 'spin' : ''}/> Check</button><button className="button button-outline button-small" onClick={() => onExplore(item.id)}><ExternalLink size={15}/> Explore</button><button className="icon-button danger-button" disabled={busyId !== null} onClick={() => remove(item)} title={`Remove ${item.name}`} aria-label={`Remove ${item.name}`}><Trash2 size={17}/></button></div>
        </div>)}</div>}
    </section>
    <div className="page-bottom-note"><ArrowRight size={15}/> Migration analysis and schema drift comparison are coming in Step 2.</div>
  </div>;
}
