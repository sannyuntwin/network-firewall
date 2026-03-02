import React, { useState, useEffect } from 'react';
import {
    Table,
    Card,
    Typography,
    Space,
    Tag,
    Button,
    Input,
    Select,
    Tooltip,
    Badge,
    Progress,
    Statistic,
    Row,
    Col,
    Alert
} from 'antd';
import {
    GlobalOutlined,
    DisconnectOutlined,
    ReloadOutlined,
    SearchOutlined,
    FilterOutlined,
} from '@ant-design/icons';
import styled from 'styled-components';
import { apiService } from '../services/api';

const { Title, Text } = Typography;
const { Search } = Input;
const { Option } = Select;

const StyledCard = styled(Card)`
  .ant-card-head {
    border-bottom: 1px solid #f0f0f0;
  }
`;

const ConnectionStatus = styled(Tag)`
  margin: 0;
`;

const BandwidthBar = styled(Progress)`
  .ant-progress-text {
    font-size: 12px;
  }
`;

const Connections = () => {
    const [connections, setConnections] = useState([]);
    const [filteredConnections, setFilteredConnections] = useState([]);
    const [loading, setLoading] = useState(false);
    const [searchText, setSearchText] = useState('');
    const [protocolFilter, setProtocolFilter] = useState('all');
    const [stateFilter, setStateFilter] = useState('all');
    const [stats, setStats] = useState({
        total: 0,
        active: 0,
        tcp: 0,
        udp: 0,
        icmp: 0,
    });

    useEffect(() => {
        loadConnections();
        const interval = setInterval(loadConnections, 5000); // Refresh every 5 seconds
        return () => clearInterval(interval);
    }, []);

    useEffect(() => {
        filterConnections();
    }, [connections, searchText, protocolFilter, stateFilter]);

    const loadConnections = async () => {
        try {
            setLoading(true);
            const response = await apiService.getConnections();
            const data = response.data || {};
            setConnections(data.connections || []);

            // Calculate stats
            const connectionsList = data.connections || [];
            const stats = {
                total: connectionsList.length,
                active: connectionsList.filter(c => c.state === 'established').length,
                tcp: connectionsList.filter(c => c.protocol === 'TCP').length,
                udp: connectionsList.filter(c => c.protocol === 'UDP').length,
                icmp: connectionsList.filter(c => c.protocol === 'ICMP').length,
            };
            setStats(stats);
        } catch (error) {
            console.error('Failed to load connections:', error);
        } finally {
            setLoading(false);
        }
    };

    const filterConnections = () => {
        let filtered = connections;

        // Filter by search text
        if (searchText) {
            filtered = filtered.filter(conn =>
                conn.source_ip.includes(searchText) ||
                conn.dest_ip.includes(searchText) ||
                conn.source_port.toString().includes(searchText) ||
                conn.dest_port.toString().includes(searchText)
            );
        }

        // Filter by protocol
        if (protocolFilter !== 'all') {
            filtered = filtered.filter(conn => conn.protocol === protocolFilter);
        }

        // Filter by state
        if (stateFilter !== 'all') {
            filtered = filtered.filter(conn => conn.state === stateFilter);
        }

        setFilteredConnections(filtered);
    };

    const handleDisconnect = (connectionId) => {
        // In a real implementation, this would call the API to disconnect the connection
        console.log('Disconnect connection:', connectionId);
    };

    const formatBytes = (bytes) => {
        if (bytes === 0) return '0 B';
        const k = 1024;
        const sizes = ['B', 'KB', 'MB', 'GB'];
        const i = Math.floor(Math.log(bytes) / Math.log(k));
        return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
    };

    const formatDuration = (seconds) => {
        if (seconds < 60) return `${seconds}s`;
        if (seconds < 3600) return `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
        return `${Math.floor(seconds / 3600)}h ${Math.floor((seconds % 3600) / 60)}m`;
    };

    const getBandwidthPercentage = (bytes) => {
        // Calculate percentage based on 1MB as max for visualization
        const maxBytes = 1024 * 1024;
        return Math.min((bytes / maxBytes) * 100, 100);
    };

    const columns = [
        {
            title: 'Connection ID',
            dataIndex: 'id',
            key: 'id',
            width: 120,
            render: (text) => <Text code>{text}</Text>,
        },
        {
            title: 'Source',
            key: 'source',
            render: (_, record) => (
                <Space direction="vertical" size="small">
                    <Text strong>{record.source_ip}</Text>
                    <Text type="secondary">Port: {record.source_port}</Text>
                </Space>
            ),
        },
        {
            title: 'Destination',
            key: 'destination',
            render: (_, record) => (
                <Space direction="vertical" size="small">
                    <Text strong>{record.dest_ip}</Text>
                    <Text type="secondary">Port: {record.dest_port}</Text>
                </Space>
            ),
        },
        {
            title: 'Protocol',
            dataIndex: 'protocol',
            key: 'protocol',
            width: 80,
            render: (protocol) => {
                const color = protocol === 'TCP' ? 'blue' : protocol === 'UDP' ? 'green' : 'orange';
                return <Tag color={color}>{protocol}</Tag>;
            },
        },
        {
            title: 'State',
            dataIndex: 'state',
            key: 'state',
            width: 100,
            render: (state) => {
                const color = state === 'established' ? 'green' : state === 'new' ? 'blue' : 'orange';
                return <ConnectionStatus color={color}>{state.toUpperCase()}</ConnectionStatus>;
            },
        },
        {
            title: 'Duration',
            dataIndex: 'duration',
            key: 'duration',
            width: 100,
            render: (duration) => <Text>{formatDuration(duration)}</Text>,
        },
        {
            title: 'Bandwidth',
            key: 'bandwidth',
            width: 200,
            render: (_, record) => (
                <Space direction="vertical" size="small" style={{ width: '100%' }}>
                    <div>
                        <Text type="secondary" style={{ fontSize: '12px' }}>
                            ↑ {formatBytes(record.bytes_sent)}
                        </Text>
                        <BandwidthBar
                            percent={getBandwidthPercentage(record.bytes_sent)}
                            size="small"
                            showInfo={false}
                            strokeColor="#52c41a"
                        />
                    </div>
                    <div>
                        <Text type="secondary" style={{ fontSize: '12px' }}>
                            ↓ {formatBytes(record.bytes_received)}
                        </Text>
                        <BandwidthBar
                            percent={getBandwidthPercentage(record.bytes_received)}
                            size="small"
                            showInfo={false}
                            strokeColor="#1890ff"
                        />
                    </div>
                </Space>
            ),
        },
        {
            title: 'Actions',
            key: 'actions',
            width: 100,
            render: (_, record) => (
                <Space>
                    <Tooltip title="View Details">
                        <Button
                            type="text"
                            icon={<EyeOutlined />}
                            size="small"
                        />
                    </Tooltip>
                    <Tooltip title="Disconnect">
                        <Button
                            type="text"
                            danger
                            icon={<DisconnectOutlined />}
                            size="small"
                            onClick={() => handleDisconnect(record.id)}
                        />
                    </Tooltip>
                </Space>
            ),
        },
    ];

    return (
        <Space direction="vertical" size="large" style={{ width: '100%' }}>
            {/* Connection Stats */}
            <Row gutter={[16, 16]}>
                <Col xs={24} sm={12} md={6}>
                    <Card>
                        <Statistic
                            title="Total Connections"
                            value={stats.total}
                            prefix={<GlobalOutlined />}
                            valueStyle={{ color: '#1890ff' }}
                        />
                    </Card>
                </Col>
                <Col xs={24} sm={12} md={6}>
                    <Card>
                        <Statistic
                            title="Active Connections"
                            value={stats.active}
                            prefix={<GlobalOutlined />}
                            valueStyle={{ color: '#52c41a' }}
                        />
                    </Card>
                </Col>
                <Col xs={24} sm={12} md={6}>
                    <Card>
                        <Statistic
                            title="TCP Connections"
                            value={stats.tcp}
                            prefix={<GlobalOutlined />}
                            valueStyle={{ color: '#1890ff' }}
                        />
                    </Card>
                </Col>
                <Col xs={24} sm={12} md={6}>
                    <Card>
                        <Statistic
                            title="UDP Connections"
                            value={stats.udp}
                            prefix={<GlobalOutlined />}
                            valueStyle={{ color: '#52c41a' }}
                        />
                    </Card>
                </Col>
            </Row>

            {/* Connection Table */}
            <StyledCard
                title={
                    <Space>
                        <GlobalOutlined />
                        <Title level={4} style={{ margin: 0 }}>Active Connections</Title>
                        <Badge count={filteredConnections.length} showZero={false}>
                            <Tag color="blue">Active</Tag>
                        </Badge>
                    </Space>
                }
                extra={
                    <Space>
                        <Search
                            placeholder="Search connections..."
                            allowClear
                            style={{ width: 200 }}
                            onChange={(e) => setSearchText(e.target.value)}
                            prefix={<SearchOutlined />}
                        />
                        <Select
                            value={protocolFilter}
                            onChange={setProtocolFilter}
                            style={{ width: 120 }}
                            prefix={<FilterOutlined />}
                        >
                            <Option value="all">All Protocols</Option>
                            <Option value="TCP">TCP</Option>
                            <Option value="UDP">UDP</Option>
                            <Option value="ICMP">ICMP</Option>
                        </Select>
                        <Select
                            value={stateFilter}
                            onChange={setStateFilter}
                            style={{ width: 120 }}
                        >
                            <Option value="all">All States</Option>
                            <Option value="new">New</Option>
                            <Option value="established">Established</Option>
                            <Option value="closing">Closing</Option>
                        </Select>
                        <Button
                            icon={<ReloadOutlined />}
                            onClick={loadConnections}
                            loading={loading}
                        >
                            Refresh
                        </Button>
                    </Space>
                }
            >
                {filteredConnections.length === 0 ? (
                    <div style={{ textAlign: 'center', padding: '50px' }}>
                        <GlobalOutlined style={{ fontSize: '48px', color: '#ccc' }} />
                        <div style={{ marginTop: '16px', color: '#999' }}>
                            {connections.length === 0 ? 'No active connections' : 'No connections match your filters'}
                        </div>
                    </div>
                ) : (
                    <Table
                        columns={columns}
                        dataSource={filteredConnections}
                        rowKey="id"
                        loading={loading}
                        pagination={{
                            pageSize: 10,
                            showSizeChanger: true,
                            showQuickJumper: true,
                            showTotal: (total, range) => `${range[0]}-${range[1]} of ${total} connections`,
                        }}
                        scroll={{ x: 1200 }}
                    />
                )}
            </StyledCard>

            {/* Connection Info Alert */}
            <Alert
                message="Connection Monitoring"
                description="This table shows all active network connections passing through the firewall. You can monitor bandwidth usage, connection duration, and manage connections from here."
                type="info"
                showIcon
                icon={<LinkOutlined />}
            />
        </Space>
    );
};

export default Connections;
