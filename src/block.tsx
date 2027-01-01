import '@fontsource-variable/inter/index.css';
import { createRoot } from 'react-dom/client';
import { BlockApp } from './BlockScreen';
import './styles.css';

createRoot(document.getElementById('root')!).render(<BlockApp />);
