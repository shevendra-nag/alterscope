import { useState, type FormEvent } from 'react';
import { ArrowRight, Check, Eye, EyeOff, LoaderCircle, LockKeyhole, ShieldCheck } from 'lucide-react';
import { api } from '../lib/api';
import type { User } from '../lib/types';
import { Brand } from '../components/Brand';

export function AuthPage({ needsSetup, onLogin }: { needsSetup: boolean; onLogin: (user: User) => void }) {
  const [name, setName] = useState('');
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [setupToken, setSetupToken] = useState('');
  const [showPassword, setShowPassword] = useState(false);
  const [error, setError] = useState('');
  const [submitting, setSubmitting] = useState(false);

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (submitting) return;
    setSubmitting(true);
    setError('');
    try {
      const user = needsSetup
        ? await api.post<User>('/auth/setup', { display_name: name, email, password, setup_token: setupToken })
        : await api.post<User>('/auth/login', { email, password });
      onLogin(user);
    } catch (err) {
      setError(err instanceof Error ? err.message : 'Unable to sign in');
    } finally { setSubmitting(false); }
  }

  return (
    <div className="auth-page">
      <aside className="auth-aside">
        <Brand />
        <div className="auth-visual" aria-hidden="true">
          <div className="orbit orbit-1"/><div className="orbit orbit-2"/><div className="orbit orbit-3"/>
          <div className="auth-visual-center"><span className="visual-node"><span/></span></div>
          <span className="orbit-label orbit-label-top">SCHEMA · VISIBLE</span>
          <span className="orbit-label orbit-label-bottom">CHANGES · UNDERSTOOD</span>
        </div>
        <div className="auth-aside-copy">
          <div className="eyebrow eyebrow-light">KNOW YOUR DATABASE</div>
          <h2>Clarity in every<br/><em>column.</em></h2>
          <p>One secure workspace to explore PostgreSQL schemas and understand the structures your applications depend on.</p>
          <div className="auth-features"><span><Check size={15}/> Read-only discovery</span><span><Check size={15}/> Encrypted connections</span></div>
        </div>
        <div className="auth-aside-bottom">ALTERSCOPE / OPEN SOURCE</div>
      </aside>
      <main className="auth-content">
        <div className="auth-topmark"><ShieldCheck size={17}/> SELF-HOSTED & PRIVATE</div>
        <div className="auth-form-area">
          <div className="eyebrow">{needsSetup ? 'GETTING STARTED' : 'WELCOME BACK'}</div>
          <h1>{needsSetup ? 'Set up your workspace.' : 'Welcome back.'}</h1>
          <p className="auth-lead">{needsSetup ? 'Create the first administrator account to start exploring your databases.' : 'Sign in to continue working with your database landscape.'}</p>
          <form onSubmit={submit} className="auth-form">
            {needsSetup && <label className="field"><span>Your name</span><input required maxLength={100} autoComplete="name" value={name} onChange={e => setName(e.target.value)} placeholder="Full name"/></label>}
            <label className="field"><span>Email address</span><input required type="email" autoComplete="username" value={email} onChange={e => setEmail(e.target.value)} placeholder="you@company.com"/></label>
            <label className="field"><span>Password</span><div className="input-wrap input-plain"><input required minLength={needsSetup ? 12 : undefined} type={showPassword ? 'text' : 'password'} autoComplete={needsSetup ? 'new-password' : 'current-password'} value={password} onChange={e => setPassword(e.target.value)} placeholder={needsSetup ? 'At least 12 characters' : 'Enter your password'}/><button className="input-action" type="button" aria-label={showPassword ? 'Hide password' : 'Show password'} onClick={() => setShowPassword(v => !v)}>{showPassword ? <EyeOff size={18}/> : <Eye size={18}/>}</button></div></label>
            {needsSetup && <label className="field"><span>Bootstrap token</span><div className="input-wrap"><LockKeyhole size={17}/><input required type="password" autoComplete="off" value={setupToken} onChange={e => setSetupToken(e.target.value)} placeholder="From your .env configuration"/></div><small>Set BOOTSTRAP_TOKEN in your environment to authorize initial setup.</small></label>}
            {error && <div className="form-error" role="alert">{error}</div>}
            <button className="button button-primary auth-submit" disabled={submitting} type="submit">
              {submitting ? <LoaderCircle size={18} className="spin"/> : null}
              {needsSetup ? 'Create administrator' : 'Sign in to AlterScope'}
              {!submitting && <ArrowRight size={18}/>}
            </button>
          </form>
          <p className="auth-footnote">Your database credentials stay encrypted in your own environment. No third-party cloud required.</p>
        </div>
        <div className="auth-content-bottom">© {new Date().getFullYear()} AlterScope <span>•</span> Built for thoughtful engineering</div>
      </main>
    </div>
  );
}
