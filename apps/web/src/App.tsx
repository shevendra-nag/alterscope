import { useCallback, useEffect, useState } from 'react';
import { Activity, ArrowUpRight, Bell, CircleAlert, Database, DatabaseZap, GitCompareArrows, LayoutDashboard, LogOut, Menu, ShieldCheck, X } from 'lucide-react';
import { Brand } from './components/Brand';
import { CreateConnection } from './components/CreateConnection';
import { Loading } from './components/Elements';
import { api } from './lib/api';
import { initials } from './lib/format';
import type { Connection, User, View } from './lib/types';
import { ActivityPage } from './pages/ActivityPage';
import { AuthPage } from './pages/AuthPage';
import { ConnectionsPage } from './pages/ConnectionsPage';
import { ExplorerPage } from './pages/ExplorerPage';
import { OverviewPage } from './pages/OverviewPage';

type AppMode = 'loading' | 'error' | 'setup' | 'login' | 'workspace';

const views = [
  { key: 'overview', label: 'Overview', icon: LayoutDashboard },
  { key: 'connections', label: 'Connections', icon: Database },
  { key: 'explorer', label: 'Schema explorer', icon: GitCompareArrows },
  { key: 'activity', label: 'Activity', icon: Activity },
] as const;

function App() {
  const [mode, setMode] = useState<AppMode>('loading');
  const [user, setUser] = useState<User | null>(null);
  const [view, setView] = useState<View>('overview');
  const [exploreId, setExploreId] = useState<number | null>(null);
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const [createOpen, setCreateOpen] = useState(false);
  const [revision, setRevision] = useState(0);
  const [message, setMessage] = useState<{ text: string; error: boolean } | null>(null);

  const initialize = useCallback(async () => {
    setMode('loading');
    try {
      const current = await api.get<User>('/auth/me');
      setUser(current);
      setMode('workspace');
    } catch {
      try {
        const result = await api.get<{ needs_setup: boolean }>('/auth/setup-status');
        setMode(result.needs_setup ? 'setup' : 'login');
      } catch { setMode('error'); }
    }
  }, []);

  useEffect(() => { void initialize(); }, [initialize]);
  useEffect(() => {
    if (!message) return;
    const timer = setTimeout(() => setMessage(null), 5500);
    return () => clearTimeout(timer);
  }, [message]);

  function notify(text: string, error = false) { setMessage({ text, error }); }
  function navigate(next: View) { setView(next); setSidebarOpen(false); }
  function explore(id: number) { setExploreId(id); navigate('explorer'); }
  function saved(connection: Connection) {
    setCreateOpen(false);
    setRevision(revision => revision + 1);
    notify(`${connection.name} added. Run a connection check to verify access.`);
    navigate('connections');
  }
  async function logout() {
    try { await api.post<void>('/auth/logout'); setUser(null); setMode('login'); setView('overview'); }
    catch (err) { notify(err instanceof Error ? err.message : 'Unable to sign out', true); }
  }

  if (mode === 'loading') return <div className="app-loading"><Brand/><Loading label="Preparing your workspace…"/></div>;
  if (mode === 'error') return <div className="app-error"><div className="brand-mark"><CircleAlert size={24}/></div><h1>Unable to reach AlterScope</h1><p>Check that the API and PostgreSQL services are running, then retry.</p><button className="button button-primary" onClick={() => void initialize()}>Try again</button></div>;
  if (mode === 'setup' || mode === 'login') return <AuthPage needsSetup={mode === 'setup'} onLogin={person => { setUser(person); setMode('workspace'); }} />;

  return (
    <div className="app-shell">
      <div className={`mobile-overlay ${sidebarOpen ? 'is-visible' : ''}`} onClick={() => setSidebarOpen(false)} aria-hidden="true"/>
      <aside className={`sidebar ${sidebarOpen ? 'sidebar-open' : ''}`}>
        <div className="sidebar-top"><Brand/><button className="sidebar-close icon-button" onClick={() => setSidebarOpen(false)} aria-label="Close navigation"><X size={21}/></button></div>
        <div className="workspace-switcher"><span className="workspace-symbol"><DatabaseZap size={19}/></span><div><strong>My workspace</strong><small>Personal instance</small></div></div>
        <div className="sidebar-nav-label">WORKSPACE</div>
        <nav className="sidebar-nav" aria-label="Primary navigation">{views.map(item => <button className={`nav-item ${view === item.key ? 'selected' : ''}`} key={item.key} onClick={() => navigate(item.key)}><item.icon size={19} strokeWidth={1.9}/><span>{item.label}</span>{view === item.key && <span className="nav-selected-dot"/>}</button>)}</nav>
        <div className="sidebar-nav-label sidebar-label-spaced">TOOLS</div>
        <div className="sidebar-tool-note"><ShieldCheck size={17}/><div><strong>Read-only inspection</strong><span>Connected databases stay unchanged.</span></div></div>
        <div className="sidebar-spacer"/>
        <div className="sidebar-promo"><span className="promo-dot"/> <span className="promo-label">NEXT IN STEPS 2–4</span><h3>See every change before it happens.</h3><p>Migration risk scoring, schema drift detection and simulations are on the roadmap.</p><span className="promo-more">Roadmap <ArrowUpRight size={14}/></span></div>
        <div className="sidebar-bottom"><span>AlterScope v0.1.0</span><span className="bottom-status"><span/> SELF-HOSTED</span></div>
      </aside>

      <div className="main-area">
        <header className="topbar">
          <div className="topbar-left"><button className="mobile-menu icon-button" onClick={() => setSidebarOpen(true)} aria-label="Open navigation"><Menu size={23}/></button><span className="crumb-base">Workspace</span><span className="crumb-separator">/</span><strong>{views.find(item => item.key === view)?.label}</strong></div>
          <div className="topbar-right"><span className="topbar-tag"><ShieldCheck size={14}/> PRIVATE INSTANCE</span><div className="topbar-divider"/><div className="topbar-user" title={user?.email || ''}><span className="avatar">{initials(user?.display_name || 'A')}</span><span>{user?.display_name}</span></div><button className="icon-button topbar-logout" title="Sign out" aria-label="Sign out" onClick={() => void logout()}><LogOut size={19}/></button></div>
        </header>
        <main className="content-area">
          {view === 'overview' && <OverviewPage revision={revision} onAdd={() => setCreateOpen(true)} onConnections={() => navigate('connections')} onExplore={explore}/>}
          {view === 'connections' && <ConnectionsPage revision={revision} onAdd={() => setCreateOpen(true)} onExplore={explore} onNotify={notify} onChanged={() => setRevision(value => value + 1)}/>}
          {view === 'explorer' && <ExplorerPage selectedConnection={exploreId} revision={revision} onAdd={() => setCreateOpen(true)}/>}
          {view === 'activity' && <ActivityPage revision={revision}/>}
        </main>
        <footer className="main-footer"><span>© {new Date().getFullYear()} AlterScope · Your data, your infrastructure</span><span><ShieldCheck size={14}/> Built with privacy in mind</span></footer>
      </div>
      {createOpen && <CreateConnection onClose={() => setCreateOpen(false)} onSaved={saved}/>}
      {message && <div className={`toast ${message.error ? 'toast-error' : ''}`} role={message.error ? 'alert' : 'status'}><span>{message.error ? <CircleAlert size={18}/> : <Bell size={18}/>}</span><p>{message.text}</p><button aria-label="Dismiss notification" onClick={() => setMessage(null)}><X size={17}/></button></div>}
    </div>
  );
}

export default App;
