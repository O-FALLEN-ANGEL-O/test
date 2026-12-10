import { useEffect, useRef } from 'react';
import { gsap, isTouch } from '../lib/motion';

/**
 * Dot + trailing ring that replace the mouse pointer on desktop. The ring grows over
 * links and buttons, and the whole thing hides over text fields, outside the window,
 * and while a modal dialog is open (see the cursor rules in index.css).
 */
export default function Cursor() {
  const dot = useRef<HTMLDivElement>(null);
  const ring = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (isTouch) return;
    const root = document.documentElement;
    root.classList.add('has-cursor');
    const dx = gsap.quickTo(dot.current, 'x', { duration: 0.06, ease: 'power2' });
    const dy = gsap.quickTo(dot.current, 'y', { duration: 0.06, ease: 'power2' });
    const rx = gsap.quickTo(ring.current, 'x', { duration: 0.28, ease: 'power3' });
    const ry = gsap.quickTo(ring.current, 'y', { duration: 0.28, ease: 'power3' });
    let shown = false;

    const move = (e: PointerEvent) => {
      if (e.pointerType !== 'mouse') return;
      if (!shown) {
        // First move after entering: jump straight there instead of sliding in from the corner.
        gsap.set([dot.current, ring.current], { x: e.clientX, y: e.clientY });
        root.classList.add('cursor-visible');
        shown = true;
      }
      dx(e.clientX);
      dy(e.clientY);
      rx(e.clientX);
      ry(e.clientY);
      const target = e.target as HTMLElement;
      root.classList.toggle('cursor-text', !!target.closest('input, textarea, select'));
      ring.current?.classList.toggle('is-hover', !!target.closest('a, button, label, [role=button], [data-cursor]'));
    };
    const hide = () => {
      root.classList.remove('cursor-visible');
      shown = false;
    };
    const down = () => gsap.to(ring.current, { scale: 0.8, duration: 0.15 });
    const up = () => gsap.to(ring.current, { scale: 1, duration: 0.3, ease: 'back.out(3)' });
    const leaveWindow = (e: MouseEvent) => {
      if (!e.relatedTarget) hide();
    };

    window.addEventListener('pointermove', move);
    window.addEventListener('pointerdown', down);
    window.addEventListener('pointerup', up);
    document.addEventListener('mouseout', leaveWindow);
    window.addEventListener('blur', hide);
    return () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerdown', down);
      window.removeEventListener('pointerup', up);
      document.removeEventListener('mouseout', leaveWindow);
      window.removeEventListener('blur', hide);
      root.classList.remove('has-cursor', 'cursor-visible', 'cursor-text');
    };
  }, []);

  if (isTouch) return null;
  return (
    <>
      <div ref={ring} className="cursor-ring" aria-hidden="true" />
      <div ref={dot} className="cursor-dot" aria-hidden="true" />
    </>
  );
}
