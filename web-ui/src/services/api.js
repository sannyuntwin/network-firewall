import axios from 'axios';

const API_BASE_URL = '/api';

const api = axios.create({
    baseURL: API_BASE_URL,
    headers: {
        'Content-Type': 'application/json',
    },
});

export const apiService = {
    // Connections
    getConnections: () => api.get('/connections'),
    disconnectConnection: (id) => api.post(`/connections/${id}/disconnect`),

    // Rules
    getRules: () => api.get('/rules'),
    addRule: (rule) => api.post('/rules', rule),
    updateRule: (id, rule) => api.put(`/rules/${id}`, rule),
    deleteRule: (id) => api.delete(`/rules/${id}`),

    // Stats
    getStats: () => api.get('/stats'),
};
