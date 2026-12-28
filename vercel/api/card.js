// GET /card.svg?u=<GitHub 아이디>&theme=light|dark&lang=en|ko&repos=owner/name,…&n=0-3&period=all|12m
import { handle } from '../lib/handler.js';

export const config = { runtime: 'edge' };
export default request => handle(request, 'card');
