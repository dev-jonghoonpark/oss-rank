// GET /badge.svg?u=<GitHub 아이디>&lang=en|ko&period=12m|all
import { handle } from '../lib/handler.js';

export const config = { runtime: 'edge' };
export default request => handle(request, 'badge');
