import React, { useState, useEffect } from 'react';
import { Row, Col, Card, Statistic, Typography, Table, Tag, Space, Alert } from 'antd';
import * as Icons from '@ant-design/icons';
import styled from 'styled-components';
import { apiService } from '../services/api';

const { Title, Text } = Typography;

const StatusCard = styled(Card)`
  .ant-card-body {
    padding: 24px;
  }
`;

const Dashboard = () => {
    const [stats, setStats] = useState({
        totalConnections: 0,
        activeRules: 0,
        blockedThreats: 0,
        uptime: '0d 0h 0m',
    });
    const [loading, setLoading] = useState(true);

    useEffect(() => {
        // In a real app, combine these calls
        const loadStats = async () => {
            try {
                setLoading(true);
                // Simulate loading data if backend is not available
                setStats({
                    totalConnections: 1245,
                    activeRules: 56,
                    blockedThreats: 342,
                    uptime: '15d 4h 23m',
                });
            } finally {
                setLoading(false);
            }
        };
        loadStats();
    }, []);

    return (
        <Space direction="vertical" size="large" style={{ width: '100%' }}>
            <Title level={2}>Network Firewall Overview</Title>

            <Row gutter={[16, 16]}>
                <Col xs={24} sm={12} md={6}>
                    <Card bordered={false}>
                        <Statistic
                            title="Total Connections"
                            value={stats.totalConnections}
                            prefix={<Icons.LinkOutlined />}
                            valueStyle={{ color: '#1890ff' }}
                        />
                    </Card>
                </Col>
                <Col xs={24} sm={12} md={6}>
                    <Card bordered={false}>
                        <Statistic
                            title="Active Threats"
                            value={stats.activeThreats}
                            prefix={<Icons.WarningOutlined />}
                            valueStyle={{ color: '#ff4d4f' }}
                        />
                    </Card>
                </Col>
                <Col xs={24} sm={12} md={6}>
                    <Card bordered={false}>
                        <Statistic
                            title="System Status"
                            value="Secure"
                            prefix={<Icons.CheckCircleOutlined />}
                            valueStyle={{ color: '#52c41a' }}
                        />
                    </Card>
                </Col>
                <Col xs={24} sm={12} md={6}>
                    <Card bordered={false}>
                        <Statistic
                            title="Uptime"
                            value="99.9%"
                            prefix={<Icons.ThunderboltOutlined />}
                            valueStyle={{ color: '#faad14' }}
                        />
                    </Card>
                </Col>
            </Row>

            <Row gutter={[16, 16]}>
                <Col span={16}>
                    <StyledCard title={<Space><Icons.DashboardOutlined /> Network Throughput</Space>}>
                        <div style={{ height: 300, display: 'flex', alignItems: 'center', justifyContent: 'center', background: '#fafafa', borderRadius: 8 }}>
                            <Icons.InfoCircleOutlined style={{ fontSize: 48, color: '#bfbfbf' }} />
                            <Text type="secondary" style={{ marginLeft: 16 }}>Throughput chart visualization would go here</Text>
                        </div>
                    </StyledCard>
                </Col>
                <Col span={8}>
                    <StyledCard title={<Space><Icons.SafetyOutlined /> Recent Events</Space>}>
                        <div style={{ height: 300, overflowY: 'auto' }}>
                            {[1, 2, 3, 4, 5].map(i => (
                                <div key={i} style={{ padding: '12px 0', borderBottom: i < 5 ? '1px solid #f0f0f0' : 'none' }}>
                                    <Space direction="vertical" size={0}>
                                        <Text strong>Intrusion attempt blocked</Text>
                                        <Text type="secondary" style={{ fontSize: 12 }}>IP: 192.168.1.{100 + i} • 5 mins ago</Text>
                                    </Space>
                                </div>
                            ))}
                        </div>
                    </StyledCard>
                </Col>
            </Row>

            <Row gutter={[16, 16]}>
                <Col xs={24} lg={16}>
                    <Card title="Recent Activity" extra={<a href="/logs">View All</a>}>
                        <Table
                            pagination={false}
                            size="middle"
                            columns={[
                                { title: 'Time', dataIndex: 'time', key: 'time' },
                                { title: 'Event', dataIndex: 'event', key: 'event' },
                                { title: 'Status', dataIndex: 'status', key: 'status', render: (s) => <Tag color={s === 'Blocked' ? 'red' : 'green'}>{s}</Tag> }
                            ]}
                            dataSource={[
                                { key: '1', time: '10:24:55', event: 'Inbound connection from 192.168.1.55', status: 'Allowed' },
                                { key: '2', time: '10:25:01', event: 'Suspicious payload from 45.23.11.2', status: 'Blocked' },
                                { key: '3', time: '10:28:12', event: 'Outbound HTTP request to google.com', status: 'Allowed' },
                            ]}
                        />
                    </Card>
                </Col>
                <Col xs={24} lg={8}>
                    <Card title="Traffic Distribution">
                        {/* Visual placeholder for traffic chart */}
                        <div style={{ height: '200px', display: 'flex', alignItems: 'center', justifyContent: 'center', background: '#fafafa', border: '1px dashed #d9d9d9', borderRadius: '4px' }}>
                            <Space direction="vertical" align="center">
                                <ThunderboltOutlined style={{ fontSize: '32px', color: '#1890ff' }} />
                                <Text type="secondary">Real-time Traffic Monitor</Text>
                            </Space>
                        </div>
                    </Card>
                </Col>
            </Row>
        </Space>
    );
};

export default Dashboard;
