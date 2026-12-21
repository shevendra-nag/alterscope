import { useEffect, useMemo, useState } from 'react';
import { ArrowRight, Box, ChevronDown, ChevronRight, Columns3, Database, FileCode2, GitBranch, Hash, KeyRound, Layers3, Network, Plus, Search, Table2 } from 'lucide-react';
import { api } from '../lib/api';
import type { Connection, SchemaInfo, TableDetail, TableInfo } from '../lib/types';
import { readableSize } from '../lib/format';
import { EmptyState, Loading } from '../components/Elements';

interface Props { selectedConnection: number | null; revision: number; onAdd: () => void }
type DetailTab = 'columns' | 'indexes' | 'relations';

export function ExplorerPage({ selectedConnection, revision, onAdd }: Props) {
  const [connections, setConnections] = useState<Connection[]>([]);
  const [connectionId, setConnectionId] = useState<number | null>(selectedConnection);
  const [schemas, setSchemas] = useState<SchemaInfo[]>([]);
  const [schema, setSchema] = useState('');
  const [tables, setTables] = useState<TableInfo[]>([]);
  const [table, setTable] = useState<string | null>(null);
  const [detail, setDetail] = useState<TableDetail | null>(null);
  const [tab, setTab] = useState<DetailTab>('columns');
  const [search, setSearch] = useState('');
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);
  const [detailLoading, setDetailLoading] = useState(false);

  useEffect(() => { setConnectionId(selectedConnection); }, [selectedConnection]);
  useEffect(() => {
    let active = true;
    api.get<Connection[]>('/connections').then(data => {
      if (!active) return;
      setConnections(data);
      setConnectionId(current => current && data.some(item => item.id === current) ? current : (data[0]?.id ?? null));
    }).catch(err => { if (active) setError(err instanceof Error ? err.message : 'Could not load databases'); });
    return () => { active = false; };
  }, [revision]);

  useEffect(() => {
    if (!connectionId) { setSchemas([]); setSchema(''); setTables([]); setTable(null); setDetail(null); return; }
    let active = true;
    setLoading(true); setError(''); setSchemas([]); setSchema(''); setTables([]); setTable(null); setDetail(null);
    api.get<SchemaInfo[]>(`/connections/${connectionId}/schemas`)
      .then(data => { if (!active) return; setSchemas(data); setSchema(data.find(item => item.name === 'public')?.name ?? data[0]?.name ?? ''); })
      .catch(err => { if (active) setError(err instanceof Error ? err.message : 'Could not inspect database'); })
      .finally(() => { if (active) setLoading(false); });
    return () => { active = false; };
  }, [connectionId]);

  useEffect(() => {
    if (!connectionId || !schema) { setTables([]); setTable(null); setDetail(null); return; }
    let active = true;
    setLoading(true); setTables([]); setTable(null); setDetail(null); setSearch('');
    api.get<TableInfo[]>(`/connections/${connectionId}/tables?schema=${encodeURIComponent(schema)}`)
      .then(data => { if (active) setTables(data); })
      .catch(err => { if (active) setError(err instanceof Error ? err.message : 'Could not list tables'); })
      .finally(() => { if (active) setLoading(false); });
    return () => { active = false; };
  }, [connectionId, schema]);

  useEffect(() => {
    if (!connectionId || !schema || !table) { setDetail(null); return; }
    let active = true;
    setDetailLoading(true); setDetail(null); setTab('columns'); setError('');
    api.get<TableDetail>(`/connections/${connectionId}/table?schema=${encodeURIComponent(schema)}&table=${encodeURIComponent(table)}`)
      .then(data => { if (active) setDetail(data); })
      .catch(err => { if (active) setError(err instanceof Error ? err.message : 'Could not inspect table'); })
      .finally(() => { if (active) setDetailLoading(false); });
    return () => { active = false; };
  }, [connectionId, schema, table]);

  const filtered = useMemo(() => tables.filter(item => item.name.toLowerCase().includes(search.toLowerCase())), [tables, search]);
  const selected = tables.find(item => item.name === table);
  const current = connections.find(item => item.id === connectionId);

  return <div className="page-content explorer-page animate-in">
    <div className="page-heading"><div className="eyebrow">SCHEMA DISCOVERY</div><h1>Schema explorer</h1><p>Explore the structure of your PostgreSQL databases without running application queries.</p></div>
    {!connections.length && !error ? <section className="panel"><EmptyState icon={<Database size={26}/>} title="Add a database to explore" description="Once you add a connection, its schemas, tables, columns and indexes will appear here." action={<button className="button button-primary" onClick={onAdd}><Plus size={16}/> Add connection</button>}/></section> : <div className="explorer-layout">
      <aside className="explorer-sidebar panel">
        <div className="explorer-sidebar-head"><span>DATABASE</span><Database size={16}/></div>
        <select value={connectionId ?? ''} onChange={e => setConnectionId(Number(e.target.value))} aria-label="Choose database" className="explorer-select">
          {connections.map(item => <option key={item.id} value={item.id}>{item.name}</option>)}
        </select>
        <div className="explorer-sidebar-head explorer-heading-spacing"><span>SCHEMA</span><Layers3 size={15}/></div>
        {schemas.length > 0 && <select value={schema} onChange={e => setSchema(e.target.value)} className="explorer-select" aria-label="Choose schema">{schemas.map(item => <option key={item.name} value={item.name}>{item.name} ({item.tables})</option>)}</select>}
        <div className="explorer-sidebar-head explorer-heading-spacing"><span>OBJECTS <span className="item-count">{tables.length}</span></span><Table2 size={16}/></div>
        <div className="explorer-search"><Search size={15}/><input aria-label="Filter tables" placeholder="Find a table…" value={search} onChange={e => setSearch(e.target.value)}/></div>
        <div className="explorer-object-list">{filtered.map(item => <button key={item.name} className={`explorer-item ${table === item.name ? 'active' : ''}`} onClick={() => setTable(item.name)}><span className="explorer-item-icon">{item.kind === 'view' ? <FileCode2 size={15}/> : <Table2 size={15}/>}</span><span title={item.name}>{item.name}</span><ChevronRight size={14}/></button>)}
        {!filtered.length && !loading && <p className="sidebar-empty">{tables.length ? 'No matching tables' : 'No objects in this schema'}</p>}</div>
        {current && <div className="explorer-sidebar-foot"><span className="tiny-pulse"/> {current.host}</div>}
      </aside>
      <section className="explorer-main panel">
        {loading ? <Loading label="Reading PostgreSQL catalogs…"/> : error ? <div className="panel-error" role="alert">{error}</div> : !schemas.length ? <EmptyState icon={<Layers3 size={26}/>} title="No visible schemas" description="This database has no user schemas or the account cannot see them."/> : !table ? <EmptyState icon={<Box size={26}/>} title="Select a table" description="Choose a table or view from the sidebar to inspect columns, indexes and foreign key relationships."/> : detailLoading || !detail ? <Loading label="Inspecting table structure…"/> : <>
          <div className="object-breadcrumb"><span>{current?.name}</span><ChevronRight size={14}/><span>{schema}</span><ChevronRight size={14}/><strong>{table}</strong></div>
          <div className="object-header"><div className="object-header-icon"><Table2 size={25}/></div><div><span className="object-kind">{selected?.kind ?? 'TABLE'} · DATABASE OBJECT</span><h2>{table}</h2><p>{selected?.description || 'PostgreSQL schema object'}</p></div></div>
          <div className="object-metrics"><div><Columns3 size={18}/><span>Columns</span><strong>{detail.columns.length}</strong></div><div><KeyRound size={18}/><span>Indexes</span><strong>{detail.indexes.length}</strong></div><div><Network size={18}/><span>Relations</span><strong>{detail.foreign_keys.length}</strong></div><div><Hash size={18}/><span>Est. rows</span><strong>{selected?.estimated_rows.toLocaleString() ?? '—'}</strong></div></div>
          <div className="object-tabs" role="tablist" aria-label="Schema object details">
            {([{ key: 'columns', label: 'Columns', icon: Columns3 }, { key: 'indexes', label: 'Indexes', icon: KeyRound }, { key: 'relations', label: 'Relationships', icon: GitBranch }] as const).map(item => <button role="tab" aria-selected={tab === item.key} key={item.key} className={tab === item.key ? 'selected' : ''} onClick={() => setTab(item.key)}><item.icon size={16}/>{item.label}</button>)}
          </div>
          {tab === 'columns' && <div className="table-overflow"><table className="data-table schema-table"><thead><tr><th>NAME</th><th>DATA TYPE</th><th>NULLABLE</th><th>DEFAULT</th></tr></thead><tbody>{detail.columns.map(col => <tr key={col.name}><td><span className="column-name">{col.is_primary ? <KeyRound size={15} className="key-icon"/> : <Columns3 size={15}/>} {col.name}</span></td><td><code>{col.data_type}</code></td><td><span className={`tiny-tag ${col.nullable ? 'tag-muted' : 'tag-strong'}`}>{col.nullable ? 'YES' : 'NO'}</span></td><td className="default-cell"><code>{col.default_expr || '—'}</code></td></tr>)}</tbody></table></div>}
          {tab === 'indexes' && <div className="index-list">{detail.indexes.length ? detail.indexes.map(index => <div className="index-entry" key={index.name}><div><KeyRound size={17}/><strong>{index.name}</strong>{index.is_primary && <span className="tiny-tag tag-primary">PRIMARY</span>}{index.is_unique && !index.is_primary && <span className="tiny-tag">UNIQUE</span>}</div><code>{index.definition}</code></div>) : <div className="compact-empty">No indexes found for this object.</div>}</div>}
          {tab === 'relations' && <div className="index-list">{detail.foreign_keys.length ? detail.foreign_keys.map(link => <div className="index-entry" key={link.name}><div><GitBranch size={17}/><strong>{link.name}</strong><span className="relation-pill">{link.referenced_schema}.{link.referenced_table}</span></div><code>{link.definition}</code></div>) : <div className="compact-empty">No outgoing foreign keys found for this object.</div>}</div>}
          <div className="object-footer"><span><ChevronDown size={15}/> Introspection is read-only</span><span>{selected ? readableSize(selected.total_bytes) : ''}</span></div>
        </>}
      </section>
    </div>}
    <div className="page-bottom-note"><ArrowRight size={15}/> Schema diff and migration impact analysis are planned for Step 2.</div>
  </div>;
}
