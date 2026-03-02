import React from 'react';
import { BrowserRouter as Router, Routes, Route, Navigate } from 'react-router-dom';
import MainLayout from './components/Layout/MainLayout';

const App = () => {
    return (
        <Router>
            <MainLayout>
                <Routes>
                    <Route path="/dashboard" element={<div>Dashboard</div>} />
                    <Route path="/" element={<Navigate to="/dashboard" replace />} />
                </Routes>
            </MainLayout>
        </Router>
    );
};

export default App;
