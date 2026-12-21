import { useEffect, useState } from 'react';
import { Activity, Clock3, Database, ShieldCheck } from 'lucide-react';
import { api } from '../lib/api';
import type { AuditEvent } from '../lib/types';
import { relativeTime } from '../lib/format';
import { EmptyState, Loading } from '../components/Elements';

export function ActivityPage({ revision }: { revision: number }) {
  const [events, setEvents] = useState<AuditEvent[] | null>(null);
  const [error, setError] = useState('');
  useEffect(() => {
    let active = true;
    api.get<AuditEvent[]>('/activity').then(data => { if (active) setEvents(data); }).catch(err => { if (active) setError(err instanceof Error ? err.message : 'Could not load activity'); });
    return () => { active = false; };
  }, [revision]);

  return <div className="page-content animate-in"><div className="page-heading"><div className="eyebrow">AUDIT TRAIL</div><h1>Workspace activity</h1><p>A clear record of actions taken in your database workspace.</p></div>
    <section className="panel panel-spaced"><div className="panel-heading"><div><h2>Latest events</h2><p>Up to 100 recent events, newest first</p></div><Activity size={18} className="panel-heading-icon"/></div>
      {!events && !error ? <Loading label="Retrieving activity…"/> : error ? <div className="panel-error" role="alert">{error}</div> : !events?.length ? <EmptyState icon={<Clock3 size={25}/>} title="No activity yet" description="Connection changes and verification events will be recorded here."/> : <div className="full-activity-list">{events.map(event => <div className="full-activity-row" key={event.id}><span className="event-type-icon">{event.action.includes('check') ? <ShieldCheck size={18}/> : event.action.includes('connection') ? <Database size={18}/> : <Activity size={18}/>}</span><div className="full-activity-detail"><strong>{event.action.replaceAll('.', ' ')}</strong><p>{event.detail || 'Workspace event'} · {event.actor ?? 'System'}</p></div><span className="full-activity-date" title={new Date(event.created_at).toLocaleString()}>{relativeTime(event.created_at)}</span></div>)}</div>}
    </section>
  </div>;
}
