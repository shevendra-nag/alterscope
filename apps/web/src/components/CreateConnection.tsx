import { useEffect, useState, type FormEvent } from 'react';
import { Database, Eye, EyeOff, Info, LoaderCircle, LockKeyhole, Plus } from 'lucide-react';
import { api } from '../lib/api';
import type { Connection } from '../lib/types';
import { Modal } from './Elements';

export function CreateConnection({ onClose, onSaved }: {
  onClose: () => void;
  onSaved: (connection: Connection) => void;
}) {
  const [name, setName] = useState('');
  const [dsn, setDsn] = useState('');
  const [show, setShow] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');

  useEffect(() => {
    const handler = (event: KeyboardEvent) => { if (event.key === 'Escape') onClose(); };
    window.addEventListener('keydown', handler);
    return () => window.removeEventListener('keydown', handler);
  }, [onClose]);

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (busy) return;
    setBusy(true);
    setError('');
    try {
      const created = await api.post<Connection>('/connections', { name, dsn });
      setDsn('');
      onSaved(created);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Could not save connection');
    } finally { setBusy(false); }
  }

  return (
    <Modal title="Add a database" subtitle="Create a read-only connection to explore your PostgreSQL structure." onClose={onClose}>
      <form className="connection-form" onSubmit={submit}>
        <label className="field">
          <span>Connection name</span>
          <div className="input-wrap"><Database size={17}/><input autoFocus required maxLength={100} value={name} onChange={e => setName(e.target.value)} placeholder="e.g. Production analytics"/></div>
          <small>Give this connection a name your team can recognize.</small>
        </label>
        <label className="field">
          <span>PostgreSQL connection URL</span>
          <div className="input-wrap">
            <LockKeyhole size={17}/>
            <input required value={dsn} onChange={e => setDsn(e.target.value)} type={show ? 'text' : 'password'} autoComplete="off" spellCheck={false} placeholder="postgresql://user:password@host:5432/database"/>
            <button className="input-action" type="button" aria-label={show ? 'Hide URL' : 'Show URL'} onClick={() => setShow(v => !v)}>{show ? <EyeOff size={17}/> : <Eye size={17}/>}</button>
          </div>
          <small>Use a dedicated, least-privilege PostgreSQL account. Set sslmode=verify-full for remote databases.</small>
        </label>
        <div className="form-info"><Info size={17}/><span>The connection URL is encrypted before storage and is never returned through the API. Saving does not modify the target database.</span></div>
        {error && <div className="form-error" role="alert">{error}</div>}
        <div className="modal-actions">
          <button type="button" className="button button-ghost" onClick={onClose}>Cancel</button>
          <button type="submit" className="button button-primary" disabled={busy || !name.trim() || !dsn.trim()}>
            {busy ? <LoaderCircle size={17} className="spin"/> : <Plus size={17}/>} Add connection
          </button>
        </div>
      </form>
    </Modal>
  );
}
