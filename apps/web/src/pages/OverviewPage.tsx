import { useEffect, useState, type CSSProperties } from 'react';
import { Activity, ArrowRight, CheckCheck, CircleAlert, Clock3, Database, DatabaseZap, Gauge, Plus, ShieldCheck, Sparkles } from 'lucide-react';
import { api } from '../lib/api';
import type { Connection, DashboardSummary } from '../lib/types';
import { relativeTime } from '../lib/format';
import { EmptyState, Loading } from '../components/Elements';
import { Status } from '../components/Status';

interface Props {
  revision: number;
  onAdd: () => void;
  onConnections: () => void;
  onExplore: (id: number) => void;
}

export function OverviewPage({ revision, onAdd, onConnections, onExplore }: Props) {
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [error, setError] = useState('');

  useEffect(() => {
    let active = true;
    api.get<DashboardSummary>('/dashboard')
      .then(result => { if (active) { setSummary(result); setError(''); } })
      .catch(err => { if (active) setError(err instanceof Error ? err.message : 'Could not load dashboard'); });
    return () => { active = false; };
  }, [revision]);

  if (!summary && !error) return <Loading label="Building your workspace overview…"/>;
  if (error) return <div className="panel-error" role="alert">{error} <button className="text-link" onClick={() => window.location.reload()}>Reload</button></div>;
  if (!summary) return null;

  const cards = [
    { label: 'Total connections', value: summary.connections, icon: Database, note: 'Saved PostgreSQL sources', color: 'blue' },
    { label: 'Connected', value: summary.healthy, icon: CheckCheck, note: 'Last check successful', color: 'green' },
    { label: 'Need attention', value: summary.attention, icon: CircleAlert, note: 'Connection check failed', color: 'orange' },
    { label: 'Not checked', value: summary.unchecked, icon: Clock3, note: 'Awaiting first verification', color: 'purple' },
  ];
  const goodPercent = summary.connections ? Math.round(summary.healthy / summary.connections * 100) : 0;

  return (
    <div className="page-content animate-in">
      <div className="page-heading heading-with-action">
        <div><div className="eyebrow">WORKSPACE OVERVIEW</div><h1>Database landscape</h1><p>Your PostgreSQL infrastructure, all in one clear view.</p></div>
        <button className="button button-primary" onClick={onAdd}><Plus size={17}/> New connection</button>
      </div>
      <section className="overview-hero">
        <div className="hero-copy"><span className="hero-kicker"><Sparkles size={14}/> EXPLORE WITH CONFIDENCE</span><h2>Understand the structure<br/>behind every system.</h2><p>Connect your databases, inspect their schemas, and keep the essentials visible—without touching application data.</p><button className="hero-link" onClick={onConnections}>Manage connections <ArrowRight size={17}/></button></div>
        <div className="hero-art" aria-hidden="true"><div className="hero-ring hero-ring-outer"/><div className="hero-ring hero-ring-middle"/><div className="hero-ring hero-ring-inner"/><div className="hero-core"><DatabaseZap size={38}/></div><span className="hero-dot hero-dot-one"/><span className="hero-dot hero-dot-two"/></div>
      </section>
      <section className="metric-grid" aria-label="Connection statistics">
        {cards.map(card => <div className="metric-card" key={card.label}>
          <div className="metric-card-top"><span>{card.label}</span><div className={`metric-icon metric-${card.color}`}><card.icon size={19}/></div></div>
          <strong>{card.value.toLocaleString()}</strong><span className="metric-note">{card.note}</span>
        </div>)}
      </section>
      <div className="overview-layout">
        <section className="panel connections-panel">
          <div className="panel-heading"><div><h2>Recent connections</h2><p>Explore and verify your connected databases</p></div><button className="text-link" onClick={onConnections}>View all <ArrowRight size={15}/></button></div>
          {summary.recent_connections.length ? <div className="connection-table-wrap"><table className="data-table"><thead><tr><th>DATABASE</th><th>STATUS</th><th>LAST CHECKED</th><th aria-label="Explore"/></tr></thead><tbody>
            {summary.recent_connections.map((item: Connection) => <tr key={item.id}>
              <td><div className="db-cell"><span className="db-icon"><Database size={18}/></span><span><strong>{item.name}</strong><small>{item.host} · {item.database_name}</small></span></div></td>
              <td><Status status={item.status}/></td><td className="muted-cell">{relativeTime(item.checked_at)}</td>
              <td className="align-right"><button className="row-action" onClick={() => onExplore(item.id)} aria-label={`Explore ${item.name}`}><ArrowRight size={17}/></button></td>
            </tr>)}
          </tbody></table></div> : <EmptyState icon={<Database size={25}/>} title="Your workspace starts here" description="Add your first PostgreSQL connection to explore schemas, tables, columns and indexes." action={<button className="button button-primary" onClick={onAdd}><Plus size={16}/> Add a database</button>}/>}
        </section>
        <div className="right-panel-stack">
          <section className="panel health-panel"><div className="panel-heading"><div><h2>Connection health</h2><p>Latest recorded checks</p></div><Gauge size={18} className="panel-heading-icon"/></div>
            <div className="health-chart"><div className="health-number">{goodPercent}<span>%</span></div><div className="health-ring" style={{ '--progress': `${goodPercent}%` } as CSSProperties}/></div>
            <div className="health-caption"><span className="health-dot"/> {summary.healthy} of {summary.connections} connections healthy</div>
            <div className="health-breakdown"><span>Healthy</span><strong>{summary.healthy}</strong></div><div className="health-breakdown"><span>Needs attention</span><strong>{summary.attention}</strong></div>
          </section>
          <section className="privacy-card"><ShieldCheck size={24}/><h3>Read-only by design</h3><p>AlterScope uses fixed catalog queries, read-only transactions, and encrypted connection credentials.</p></section>
        </div>
      </div>
      <section className="panel activity-preview"><div className="panel-heading"><div><h2>Recent activity</h2><p>A running history of workspace actions</p></div><Activity size={18} className="panel-heading-icon"/></div>
        {summary.recent_activity.length ? <div className="activity-list">{summary.recent_activity.map(event => <div className="activity-row" key={event.id}><span className="activity-point"/><div><strong>{event.action.replaceAll('.', ' ')}</strong><small>{event.detail || 'Workspace activity'} · {event.actor || 'System'}</small></div><span className="activity-date">{relativeTime(event.created_at)}</span></div>)}</div> : <div className="compact-empty">Your workspace activity will appear here as you add and inspect connections.</div>}
      </section>
    </div>
  );
}
