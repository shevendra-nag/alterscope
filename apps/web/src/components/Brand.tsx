import { ScanSearch } from 'lucide-react';

interface BrandProps { compact?: boolean }

export function Brand({ compact = false }: BrandProps) {
  return (
    <div className="brand">
      <div className="brand-mark" aria-hidden="true"><ScanSearch size={23} strokeWidth={2.35}/></div>
      {!compact && <div className="brand-name"><strong>AlterScope</strong><span>DATABASE INTELLIGENCE</span></div>}
    </div>
  );
}
